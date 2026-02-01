import init, { Renderer } from './pkg/webgl_wasm_video_annotator.js';

const template = document.createElement('template');
template.innerHTML = `
  <style>
    :host { display: block; }
    .wrap {
      position: relative;
      display: inline-block;
      width: 100%;
      max-width: 100%;
    }
    video, canvas {
      width: 100%;
      height: auto;
      display: block;
    }
    canvas {
      position: absolute;
      inset: 0;
      pointer-events: none;
    }
    .labels {
      position: absolute;
      left: 8px;
      bottom: 8px;
      color: #e6f7ff;
      font: 14px/1.2 "Helvetica Neue", Arial, sans-serif;
      text-shadow: 0 1px 2px rgba(0,0,0,0.6);
      pointer-events: none;
    }
  </style>
  <div class="wrap">
    <video controls></video>
    <canvas></canvas>
    <div class="labels"></div>
  </div>
`;

export class VideoAnnotator extends HTMLElement {
  constructor() {
    super();
    this.attachShadow({ mode: 'open' });
    this.shadowRoot.appendChild(template.content.cloneNode(true));
    this._video = this.shadowRoot.querySelector('video');
    this._canvas = this.shadowRoot.querySelector('canvas');
    this._labels = this.shadowRoot.querySelector('.labels');
    this._renderer = null;
    this._raf = null;
    this._ready = false;
    this._resizeObserver = new ResizeObserver(() => this._syncCanvasSize());
  }

  connectedCallback() {
    this._video.src = this.getAttribute('src') || '';
    this._video.addEventListener('loadedmetadata', () => this._syncCanvasSize());
    this._resizeObserver.observe(this._video);

    this._init();
  }

  disconnectedCallback() {
    this._resizeObserver.disconnect();
    cancelAnimationFrame(this._raf);
  }

  async _init() {
    await init();
    this._renderer = new Renderer(this._canvas);
    this._ready = true;

    const annUrl = this.getAttribute('annotations');
    if (annUrl) {
      const res = await fetch(annUrl);
      const json = await res.text();
      await this._renderer.set_annotations(json);
    }

    const loop = () => {
      if (!this._ready) return;
      const time = this._video.currentTime || 0;
      this._renderer.render(time, this._canvas.width, this._canvas.height);
      this._updateLabels(time);
      this._raf = requestAnimationFrame(loop);
    };
    this._raf = requestAnimationFrame(loop);
  }

  _syncCanvasSize() {
    const rect = this._video.getBoundingClientRect();
    this._canvas.width = Math.max(1, Math.round(rect.width));
    this._canvas.height = Math.max(1, Math.round(rect.height));
  }

  async _updateLabels(time) {
    if (!this._renderer) return;
    const labels = await this._renderer.active_labels(time);
    const list = Array.isArray(labels) ? labels : [];
    this._labels.textContent = list.join(' · ');
  }
}

customElements.define('video-annotator', VideoAnnotator);
