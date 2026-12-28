# Open Keys: requisitos y plan del MVP

## 1. Objetivo
Un principiante adulto conecta un teclado MIDI (referencia: Arturia MiniLab 3) o usa el del PC, toca canciones ordenadas por dificultad, aprende teoría tocando y recibe consejos concretos sobre lo que acaba de fallar.

## 2. Requisitos funcionales
| ID | Requisito | Se acepta cuando |
|----|-----------|------------------|
| RF1 | Entrada MIDI | Detecta el puerto `Minilab3 MIDI` (no MCU/DIN/ALV), reconecta en caliente y lee nota, velocidad y sustain |
| RF2 | Teclado del PC | La fila Z (octava grave) y la fila Q (aguda) cubren las 25 teclas; ← → cambian de octava |
| RF3 | Sonido | Cuatro pianos muestreados (SoundFont, motor en Rust), metrónomo y volumen |
| RF4 | Catálogo | Canciones de dominio público con grado 1 a 5, filtro por grado y mejor puntuación |
| RF5 | Práctica | Modo **Esperar** (la canción espera la nota correcta) y modo **Tempo** (50 a 100 %) |
| RF6 | Evaluación | Cada nota queda como acierto, temprana, tarde, fallada o extra; puntuación y estrellas |
| RF7 | Consejos | Salen del intento: compás, nota, desfase en ms, y un botón para repetir ese tramo en bucle |
| RF8 | Teoría | Lecciones cortas de pasos tocables: notas, intervalos, escalas, acordes, ritmo |
| RF9 | Importar MIDI | Carga `.mid`, permite elegir pistas, estima el grado y lo guarda en la biblioteca |
| RF10 | Rango de teclado | Adapta las canciones al teclado elegido: transpone por octavas y, lo que aún no cabe, lo pliega a la octava más cercana |
| RF11 | Progreso | Historial local de intentos y lecciones completadas |
| RF13 | Descargar piezas | Lista curada de Mutopia Project con licencia visible; quedan disponibles sin conexión |
| RF14 | Manos | Practicar ambas, solo derecha o solo izquierda; la app toca la otra |
| RF12 | Idioma | Español e inglés; notas Do Re Mi o C D E |

## 3. Requisitos no funcionales
- **Latencia:** MIDI → sintetizador se resuelve dentro de Rust, sin pasar por la interfaz. Buffer de audio objetivo: 256 muestras (~5 ms a 48 kHz).
- **Sin cuentas.** Solo la descarga de piezas usa internet; practicar funciona sin conexión. Los datos se guardan en la carpeta local de la app.
- **Plataformas:** macOS primero (es donde se prueba); el código no asume el sistema, Windows y Linux quedan por verificar.
- **Accesibilidad:** el estado de una nota nunca depende solo del color.

## 4. Fuera del MVP
Cuentas, nube, micrófono, pentagrama completo, editor de partituras, pads y perillas del MiniLab como controles, móvil, canciones con licencia.

## 5. Stack y arquitectura
Tauri 2 · Rust · Svelte 5 + TypeScript + Canvas · Vite · Vitest.

```
MiniLab 3 ─► midir ─┬─► sintetizador ─► cpal ─► altavoces
                    └─► motor de práctica (reloj + evaluación) ─► evento ─► interfaz
```
- `crates/core`: Rust puro y comprobable sin ventana (canciones, `.mid`, reloj, evaluación, consejos, sintetizador).
- `src-tauri`: puertos MIDI, salida de audio, comandos y archivos.
- `src/`: interfaz. Fuera de Tauri usa un backend simulado para desarrollar y probar en el navegador.

El reloj de la canción vive en Rust; la interfaz solo dibuja.

## 6. Reglas de evaluación
- Ventanas: acierto ≤ 80 ms; temprana o tarde ≤ 220 ms; más allá, fallada.
- En modo Esperar se evalúa la nota, no el tiempo.
- Puntuación: acierto 1, temprana/tarde 0,5; las notas extra restan. Estrellas en 60, 80 y 95 %.

## 7. Fases
1. Núcleo Rust con pruebas.
2. Puertos MIDI, audio y comandos Tauri.
3. Interfaz: biblioteca, práctica, teoría, importación, ajustes.
4. Canciones y lecciones.
5. Verificación: `cargo test`, Vitest, compilación de la app y revisión visual.

## 8. Pruebas
| Qué | Cómo |
|-----|------|
| Lectura de `.mid`, transposición, grado, evaluación, consejos, sintetizador | `cargo test` |
| Canciones incluidas válidas y dentro de 25 teclas | `cargo test` |
| Lecciones bilingües y dentro de 25 teclas | Vitest |
| Teclado del PC, nombres de notas, textos en ambos idiomas | Vitest |
| MiniLab 3 real, latencia percibida | Manual, con lista de comprobación |

## 9. Riesgos
- **Latencia con el teclado del PC:** pasa por la interfaz; será algo mayor que con MIDI.
- **Tamaño:** los pianos muestreados suman unos 160 MB instalados.
- **`.mid` densos:** un arreglo a dos manos puede no ser tocable en 25 teclas.
