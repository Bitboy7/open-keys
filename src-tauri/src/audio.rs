use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    BufferSize, FromSample, SizedSample, StreamConfig,
};
use openkeys_core::synth::{Cmd, Synth};
use std::sync::mpsc::{channel, Receiver, Sender};

/// ~5 ms a 48 kHz.
const BUFFER: u32 = 256;

#[derive(Clone)]
pub struct Audio {
    tx: Sender<Cmd>,
    pub error: Option<String>,
}

impl Audio {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    rx: Receiver<Cmd>,
) -> Result<cpal::Stream, cpal::Error> {
    let mut synth = Synth::new(config.sample_rate as f32);
    let channels = usize::from(config.channels);
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            while let Ok(cmd) = rx.try_recv() {
                synth.handle(cmd);
            }
            for frame in data.chunks_mut(channels) {
                let value = T::from_sample(synth.next_sample());
                frame.fill(value);
            }
        },
        |e| eprintln!("audio: {e}"),
        None,
    )
}

fn open(buffer: BufferSize) -> Result<(cpal::Stream, Sender<Cmd>), String> {
    let device = cpal::default_host().default_output_device().ok_or("no_output")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let mut config: StreamConfig = supported.into();
    config.buffer_size = buffer;
    let (tx, rx) = channel();
    let stream = match format {
        cpal::SampleFormat::F32 => build::<f32>(&device, config, rx),
        cpal::SampleFormat::I16 => build::<i16>(&device, config, rx),
        cpal::SampleFormat::I32 => build::<i32>(&device, config, rx),
        cpal::SampleFormat::U16 => build::<u16>(&device, config, rx),
        f => return Err(format!("formato {f}")),
    }
    .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, tx))
}

/// El flujo de audio vive en su propio hilo mientras dure la app.
pub fn start() -> Audio {
    let (ready_tx, ready_rx) = channel();
    std::thread::spawn(move || {
        match open(BufferSize::Fixed(BUFFER)).or_else(|_| open(BufferSize::Default)) {
            Ok((_stream, tx)) => {
                let _ = ready_tx.send(Ok(tx));
                loop {
                    std::thread::park();
                }
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e));
            }
        }
    });
    match ready_rx.recv() {
        Ok(Ok(tx)) => Audio { tx, error: None },
        other => Audio { tx: channel().0, error: Some(other.ok().and_then(Result::err).unwrap_or_default()) },
    }
}
