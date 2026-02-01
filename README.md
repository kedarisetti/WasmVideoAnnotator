# WebGL WASM Video Annotator

Rust + WASM renderer that overlays time-based annotations onto HTML video elements.

## What you get
- Rust/WASM WebGL2 renderer
- Web component (`<video-annotator>`) for easy drop-in use
- JSON-driven annotations (optional)
- Demo page in `web/index.html`

## Annotation JSON format
Array of objects:

```json
[
  {
    "start": 0.5,
    "end": 2.5,
    "label": "Intro highlight",
    "rect": { "x": 0.1, "y": 0.2, "w": 0.35, "h": 0.25 },
    "color": [0.2, 0.9, 0.6, 0.35]
  }
]
```

- `start`/`end`: seconds
- `rect`: normalized coordinates relative to the video (0..1)
- `color`: RGBA floats (0..1). Optional; defaults to cyan.
- `label`: optional text (rendered as overlay text in JS)

## Build
Requires `wasm-pack` and Rust toolchain.

```sh
wasm-pack build --target web --out-dir web/pkg
```

## Run demo
Place a `sample.mp4` in `web/` then:

```sh
python3 -m http.server 8080
```

Open `http://localhost:8080/web/`.

## Use in your app
Import the web component and add the element:

```html
<script type="module" src="/path/to/annotator.js"></script>
<video-annotator src="/videos/demo.mp4" annotations="/annotations.json"></video-annotator>
```

The component uses WebGL2 and should work in modern Firefox and Chrome.
