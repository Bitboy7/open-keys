<p align="center">
  <img src="docs/img/logo.svg" alt="Logo de Open Keys" width="160">
</p>

<h1 align="center">Open Keys</h1>

<p align="center">Español · <a href="README.en.md">English</a></p>

<p align="center">App de escritorio para aprender piano tocando, con un teclado MIDI o con el teclado del PC.</p>

## Sobre el proyecto

Open Keys nació con la idea de ser una **plataforma abierta para entusiastas de la música**, pensada sobre todo para principiantes que buscan una forma **gratuita** de practicar.

Aprender un instrumento no debería depender de poder pagar una suscripción ni de tener un piano en casa. Aquí basta con una computadora: si tienes un teclado MIDI, aunque sea pequeño, se aprovecha; si no, puedes empezar con el teclado del PC.

La propuesta es sencilla:

- **Gratuita:** sin suscripciones, pagos ni cuentas.
- **Abierta:** código con licencia MIT, para usarlo, modificarlo y compartirlo.
- **Para empezar de cero:** canciones por grado, lecciones cortas y consejos que dicen qué repetir.
- **Tuya:** carga tus propios MIDI; tu progreso se guarda en tu computadora.

El proyecto está en una primera versión (MVP) y hay mucho por mejorar.

## El problema

Quien empieza a tocar piano en casa suele chocar con tres cosas:

- **No sabe qué falló.** Repite la canción entera sin saber qué compás o qué nota corregir.
- **La teoría se queda en el papel.** Se lee, pero no se conecta con las teclas.
- **Tiene un teclado pequeño.** Muchas piezas no caben en un controlador de 25 teclas como el Arturia MiniLab 3.

## Cómo lo resuelve

- **Consejos concretos:** tras cada intento señala el compás, la nota o el desfase en milisegundos, y permite repetir ese tramo en bucle.
- **Teoría que se toca:** cada paso de una lección termina en las teclas.
- **Un color por nota:** el mismo en la pista, el teclado y las lecciones.
- **Adaptada a tu teclado:** funciona desde 25 teclas; transpone por octavas y puede tocar por ti la mano que no practiques.

## Funciones

- Canciones con grado del 1 al 5, con búsqueda y filtros por artista, estado y BPM.
- Modos **Esperar** (la canción espera la nota correcta) y **Tempo**.
- Pista **horizontal** o en **cascada**, con las notas cayendo sobre el teclado.
- Botón **Escuchar** para oír la pieza antes de tocarla.
- Cuatro pianos muestreados: cola, vertical, honky-tonk y eléctrico.
- Las canciones se adaptan al teclado elegido (25, 37, 49 o 61 teclas), moviendo de octava lo que no cabe.
- Consejos en una tarjeta flotante que se puede ocultar.
- Descarga de piezas de [Mutopia Project](https://www.mutopiaproject.org/), con su licencia visible.
- Importación de tus propios archivos `.mid`: eliges las pistas y qué mano toca cada una.
- Barra de tiempo para saltar a cualquier punto (o arrastrando la pista) y repetición al escuchar.
- Atajos: **Espacio** empieza o pausa y **Esc** detiene.
- Destello estelar en cada tecla tocada.
- Metrónomo sintetizado.
- Español e inglés; notas en Do Re Mi o C D E.
- Temas Noche y Medianoche.

Practicar funciona sin conexión y sin cuentas; internet solo se usa para descargar piezas (y, si compilas desde el código, para bajar los pianos la primera vez).

## Descargar

Los instaladores para macOS (Apple Silicon) y Windows están en la página de [releases](https://github.com/Bitboy7/open-keys/releases/latest).

## Ejecutar desde el código

Requisitos: [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/), [pnpm](https://pnpm.io/) y las [dependencias de Tauri](https://tauri.app/start/prerequisites/) de tu sistema.

```bash
pnpm install
pnpm sounds                             # descarga los pianos (~55 MB, una vez)
pnpm tauri dev                          # desarrollo
pnpm tauri build --bundles app,dmg      # instalador para macOS
```

Se ha usado en macOS con Apple Silicon. La versión de Windows se compila automáticamente pero falta probarla en un equipo real; Linux está sin verificar.

## Pruebas

```bash
pnpm sounds                             # los pianos deben estar antes de compilar
cargo test                              # núcleo en Rust
cargo test -p openkeys-core -- --ignored  # sonido de los cuatro pianos
cargo test -p open-keys -- --ignored    # descargas (usa internet)
pnpm test                               # interfaz
```

## Estructura

| Carpeta | Contenido |
|---|---|
| `crates/core` | Práctica, evaluación, lectura de MIDI y sintetizador |
| `src-tauri` | Puertos MIDI, audio, archivos y descargas |
| `src` | Interfaz en Svelte |
| `scripts` | Descarga de los pianos |
| `docs` | Requisitos y plan |

## Cómo participar

Las ideas y los reportes de errores son bienvenidos en los [issues](https://github.com/Bitboy7/open-keys/issues). Algunas formas de ayudar:

- Probar la app con otros teclados MIDI y contar qué funciona.
- Compilarla y probarla en Windows o Linux.
- Proponer canciones de dominio público y lecciones de teoría.
- Corregir o añadir traducciones.

## Créditos

Las piezas descargables provienen de Mutopia Project y conservan la licencia de cada una (dominio público o CC BY-SA). La experiencia de práctica se inspira en [Melodics](https://melodics.com/).

## Licencia

Las muestras de piano son de [FreePats](https://freepats.zenvoid.org/): piano de cola YDP, de Zenph Studios ([CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)); vertical, honky-tonk y eléctrico, CC0.

Los créditos de las fotos de los pianos están en [src/assets/pianos](src/assets/pianos/CREDITOS.md).

El código de Open Keys se distribuye bajo la [licencia MIT](LICENSE). Las piezas descargadas desde Mutopia Project mantienen su propia licencia.
