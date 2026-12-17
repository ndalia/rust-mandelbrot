const canvas = document.querySelector('#fractal');
const context = canvas.getContext('2d');
const controls = document.querySelector('#controls');
const status = document.querySelector('#status');
const initialView = { x: -0.75, y: 0, span: 3.5 };
let view = { ...initialView };
let renderer;

function draw() {
  const size = canvas.width;
  const { x, y, span } = view;
  const pointer = renderer.render_frame(size, x, y, span);
  const pixels = new Uint8ClampedArray(renderer.memory.buffer, pointer, size * size * 4);
  context.putImageData(new ImageData(pixels, size, size), 0, 0);
  document.querySelector('#zoom-in').disabled = span <= 0.0001;
  document.querySelector('#zoom-out').disabled = span >= 7;
  status.textContent = `Zoom ${(initialView.span / span).toFixed(2)}× · Center (${x.toFixed(6)}, ${y.toFixed(6)})`;
}

function zoom(factor) {
  view.span = Math.min(7, Math.max(0.0001, view.span * factor));
  draw();
}

document.querySelector('#zoom-in').addEventListener('click', () => zoom(0.5));
document.querySelector('#zoom-out').addEventListener('click', () => zoom(2));
document.querySelector('#reset').addEventListener('click', () => {
  view = { ...initialView };
  draw();
});
canvas.addEventListener('click', event => {
  if (!renderer || view.span <= 0.0001) return;
  const rect = canvas.getBoundingClientRect();
  view.x += ((event.clientX - rect.left) / rect.width - 0.5) * view.span;
  view.y -= ((event.clientY - rect.top) / rect.height - 0.5) * view.span;
  zoom(0.5);
});
canvas.addEventListener('keydown', event => {
  if (!renderer) return;
  const step = view.span / 8;
  switch (event.key) {
    case 'ArrowLeft': view.x -= step; break;
    case 'ArrowRight': view.x += step; break;
    case 'ArrowUp': view.y += step; break;
    case 'ArrowDown': view.y -= step; break;
    case '+': case '=': event.preventDefault(); zoom(0.5); return;
    case '-': event.preventDefault(); zoom(2); return;
    default: return;
  }
  event.preventDefault();
  draw();
});

fetch('./demo.wasm').then(response => {
  if (!response.ok) throw new Error('Renderer unavailable');
  return response.arrayBuffer();
}).then(bytes => WebAssembly.instantiate(bytes)).then(({ instance }) => {
  renderer = instance.exports;
  draw();
  controls.disabled = false;
}).catch(() => {
  status.textContent = 'The renderer could not load. Reload the page to try again.';
});
