---
name: Open Keys
description: Aprender piano viendo cada nota con su color
colors:
  stage: "#0f1222"
  panel: "#171b30"
  raise: "#222849"
  line: "#333b66"
  ink: "#eef0fa"
  muted: "#c4c9ea"
  rail: "#2438b8"
  accent: "#8fa2ff"
  accent-hover: "#b3c0ff"
  error: "#ff8587"
  key-white: "#e8eaf4"
  key-black: "#191d38"
  pitch-do: "#ff5d5f"
  pitch-re: "#ff9a3d"
  pitch-mi: "#ffd23f"
  pitch-fa: "#3ecf8e"
  pitch-sol: "#33c3d9"
  pitch-la: "#7d97ff"
  pitch-si: "#c77dff"
typography:
  headline:
    fontFamily: "Schibsted Grotesk Variable, system-ui, sans-serif"
    fontSize: "2rem"
    fontWeight: 700
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Schibsted Grotesk Variable, system-ui, sans-serif"
    fontSize: "1.15rem"
    fontWeight: 700
    lineHeight: 1.45
  body:
    fontFamily: "Schibsted Grotesk Variable, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.45
  label:
    fontFamily: "Schibsted Grotesk Variable, system-ui, sans-serif"
    fontSize: "0.8rem"
    fontWeight: 700
    lineHeight: 1.45
rounded:
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
spacing:
  xs: "6px"
  sm: "10px"
  md: "14px"
  lg: "24px"
components:
  button:
    backgroundColor: "{colors.raise}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    padding: "8px 14px"
  button-pill:
    rounded: "999px"
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.stage}"
    rounded: "{rounded.md}"
    padding: "8px 14px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  card:
    backgroundColor: "{colors.panel}"
    rounded: "{rounded.md}"
    padding: "18px"
  nav-rail:
    backgroundColor: "{colors.rail}"
    textColor: "{colors.ink}"
    width: "220px"
---

# Design System: Open Keys

## Overview
**Creative North Star: "Colores del solfeo"**

Una pantalla de práctica oscura, de cristal esmerilado sobre un gradient mesh profundo, con botones en forma de píldora, donde el único color vivo significa altura: la misma nota tiene el mismo color en la pista, en el teclado y en la lección. Se lee de reojo, a un brazo de distancia y con las manos sobre las teclas. No es la app de bloques de neón sobre negro.

**Key Characteristics:**
- Riel lateral cobalto con el estado MIDI al pie.
- Siete colores reservados a las notas.
- Cristal para paneles, píldoras planas para botones.
- Dos temas oscuros: Noche y Medianoche.
- Menú ocultable durante la práctica.
- Estados con forma además de color.

## Colors
Un gradient mesh fijo de azules, violetas y verde azulado profundos, un riel de cristal cobalto y un acento vincapervinca; los siete tonos vivos pertenecen a las notas.

### Primary
- **Cobalto de riel** (rail): navegación lateral.
- **Vincapervinca** (accent): acción principal, foco de controles.

### Neutral
- **Escenario, panel, relieve** (stage, panel, raise): tres capas de fondo.
- **Línea** (line): bordes y divisores.
- **Tinta y tinta suave** (ink, muted): texto principal y secundario.
- **Coral de error** (error): mensajes de error y nota fallada.

### Altura
Do, Re, Mi, Fa, Sol, La, Si (pitch-*). El sostenido hereda el color de la natural anterior y se distingue por «♯».

### Named Rules
**The El color es la nota Rule.** Los siete colores de altura se usan solo para notas y teclas; grados, estrellas y botones van en neutros o en el acento.

**The Un anillo para «ahora» Rule.** El anillo blanco marca únicamente lo que toca pulsar ahora.

**The Forma y color Rule.** Acierto ✓, temprano ‹, tarde ›, fallo ✕ con borde discontinuo: ningún estado depende solo del color.

## Typography
**Font:** Schibsted Grotesk Variable, alojada con la app (respaldo: system-ui).

### Hierarchy
- **Headline** (700, 2rem): título de pantalla; 1.6rem en práctica.
- **Title** (700, 1.15rem): encabezados de panel.
- **Body** (400, 15px): texto corrido, máximo 68ch.
- **Label** (700, 0.8rem): nombres en teclas; bloques de la pista 700.
Las cifras que cambian (velocidad, puntuación) usan números tabulares; el texto con puntuación, no.

## Layout
Riel fijo de 220px y área de trabajo. En práctica: cabecera, controles, pista flexible con panel de 280px y teclado abajo (entre 120 y 180px). Ventana mínima 1024 × 680. Márgenes de 24px; separaciones de 14px.

## Elevation & Depth
Dos niveles. **Mesh:** fondo fijo, sin animación. **Cristal:** `blur(24px) saturate(140%)`, borde blanco tenue y sombra `0 12px 32px`. Los botones son planos: sin relieve ni sombra. Con «reducir transparencia», el cristal pasa a color sólido.

**Temas.** Noche (por defecto) y Medianoche (`data-theme="midnight"`): casi negro, mesh apenas insinuado, mismos colores de nota.

**The Lectura Primero Rule.** La pista y el teclado no llevan desenfoque ni relieve: la pista es un panel casi opaco.

## Shapes
Botones en píldora (999px), 12px en campos, 16px en paneles, 20px en el menú, 8px en notas, grados y teclas. Borde discontinuo solo para lo fallado o para soltar archivos.

## Components
- **Botones:** píldoras con relleno blanco al 10 % (19 % al señalar), también en menú y selectores. El principal añade borde de acento; solo lo activo va en acento sólido con texto oscuro. Deshabilitado al 45 %. Foco: contorno de 3px en tinta.
- **Transporte:** solo iconos, con nombre accesible y ayuda al señalar; Empezar en verde, Pausa en azul y Detener en rojo. Al lado, la barra de tiempo.
- **Consejos:** tarjeta flotante sobre la pista, con la altura de su texto; se puede ocultar y se recuerda.
- **Selector segmentado:** píldoras separadas; la opción activa en acento.
- **Tarjeta/panel:** cristal, 16px de radio, 18px de relleno.
- **Navegación:** menú flotante de cristal cobalto, opciones en píldora; la activa en acento. En práctica se oculta con un botón y se recuerda la preferencia.
- **Pista (firma):** canvas horizontal, línea de ejecución blanca a 150px, 96px por pulso, anillo blanco en la nota actual.
- **Cascada:** la misma pista en vertical; cada columna coincide con su tecla y la línea de ejecución toca el teclado.
- **Teclado (firma):** teclas etiquetadas con banda de color; pulsada se rellena de su color.

## Do's and Don'ts
### Do:
- **Do** usa el mismo color por nota en pista, teclado y lección.
- **Do** escribe el nombre de la nota sobre cada bloque y tecla.
- **Do** deja la primera nota en la línea cuando la práctica está detenida y vuelve al compás a repetir al terminar.

### Don't:
- **Don't** uses un color de nota como adorno, categoría o puntuación.
- **Don't** apliques relieve a las teclas ni desenfoque a la pista, ni añadas brillos de neón fijos. El único destello es el estelar que sale de una tecla al tocarla, en su color, breve y desactivado con «reducir movimiento».
- **Don't** uses texto gris sobre el riel cobalto; va en tinta clara.
