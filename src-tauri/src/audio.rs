use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    BufferSize, FromSample, SizedSample, StreamConfig,
};
use openkeys_core::synth::{Cmd, Synth};
use std::sync::mpsc::{channel, Receiver, Sender};

/// ~5 ms a 48 kHz.
const BUFFER: u32 = 256;
const BLOCK: usize = 512;

#[derive(Clone)]
pub struct Audio {
    tx: Sender<Cmd>,
    /// Frecuencia de la salida, para preparar el piano.
    pub rate: u32,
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
    // Bloques de trabajo fijos: el hilo de audio no reserva memoria.
    let (mut left, mut right) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            while let Ok(cmd) = rx.try_recv() {
                synth.handle(cmd);
            }
            for block in data.chunks_mut(BLOCK * channels) {
                let frames = block.len() / channels;
                synth.render(&mut left[..frames], &mut right[..frames]);
                for (i, frame) in block.chunks_mut(channels).enumerate() {
                    match frame {
                        [mono] => *mono = T::from_sample((left[i] + right[i]) * 0.5),
                        [l, r, rest @ ..] => {
                            *l = T::from_sample(left[i]);
                            *r = T::from_sample(right[i]);
                            rest.fill(T::from_sample(0.0));
                        }
                        [] => {}
                    }
                }
            }
        },
        |e| eprintln!("audio: {e}"),
        None,
    )
}

fn open(buffer: BufferSize) -> Result<(cpal::Stream, Sender<Cmd>, u32), String> {
    let device = cpal::default_host().default_output_device().ok_or("no_output")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let mut config: StreamConfig = supported.into();
    config.buffer_size = buffer;
    let rate = config.sample_rate;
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
    Ok((stream, tx, rate))
}

/// El flujo de audio vive en su propio hilo mientras dure la app.
pub fn start() -> Audio {
    let (ready_tx, ready_rx) = channel();
    std::thread::spawn(move || {
        match open(BufferSize::Fixed(BUFFER)).or_else(|_| open(BufferSize::Default)) {
            Ok((_stream, tx, rate)) => {
                let _ = ready_tx.send(Ok((tx, rate)));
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
        Ok(Ok((tx, rate))) => Audio { tx, rate, error: None },
        other => Audio { tx: channel().0, rate: 48_000, error: Some(other.ok().and_then(Result::err).unwrap_or_default()) },
    }
}
