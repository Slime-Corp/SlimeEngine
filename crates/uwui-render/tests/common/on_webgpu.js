// What a host of `uwui_render::webgpu` does with the browser, for the tests (`on_webgpu.rs`): asks
// for an adapter and its device, makes the images that the canvas reads and draws into, submits,
// and reads them back. The errors that a device tells no one else are kept, and fail the test that
// caused them.

// The hosts of the test that runs.
let hosts = [];

/** Starts a test: forgets the hosts of one before it that panicked, and so never ended. */
export function begin() {
  for (const { device } of hosts) device.destroy();
  hosts = [];
}

/** Ends the test that runs: gives what its devices told no one, one error a line. */
export async function end() {
  const errors = [];
  for (const host of hosts) {
    await host.idle();
    errors.push(host.heard());
  }
  begin();
  return errors.join('');
}

/**
 * Opens a device of the level `featureLevel`: where `most`, with every limit of its adapter and
 * what times passes, else with nothing asked, the least that the level gives.
 */
export async function open(featureLevel, most) {
  // Asked for each device: an adapter gives one.
  const adapter = await navigator.gpu?.requestAdapter({ featureLevel });
  if (!adapter) throw new Error('the browser gives no adapter of WebGPU');
  const asked = {};
  if (most) {
    // An adapter that does not time passes is refused here, rather than a test left untried.
    asked.requiredFeatures = ['timestamp-query'];
    asked.requiredLimits = {};
    for (const name in adapter.limits) asked.requiredLimits[name] = adapter.limits[name];
  }
  const host = new Host(await adapter.requestDevice(asked));
  hosts.push(host);
  return host;
}

class Host {
  constructor(device) {
    this.device = device;
    this.errors = [];
    device.addEventListener('uncapturederror', ({ error }) => {
      this.errors.push(`${error.message}\n`);
    });
  }

  /** What the device told no one since the last call, one error a line. */
  heard() {
    const errors = this.errors.join('');
    this.errors = [];
    return errors;
  }

  /** Waits until the GPU has finished what was submitted, and the browser said what it refused. */
  async idle() {
    this.device.pushErrorScope('validation');
    await this.device.popErrorScope();
    await this.device.queue.onSubmittedWorkDone();
  }

  /** Loses the device, and waits until all have heard of it. */
  async lose() {
    this.device.destroy();
    await this.device.lost;
  }

  /** A target of `samples` samples a pixel, cleared to opaque black. */
  target(label, width, height, format, samples) {
    const { RENDER_ATTACHMENT, TEXTURE_BINDING, COPY_SRC } = GPUTextureUsage;
    const target = this.device.createTexture({
      label,
      size: [width, height],
      format,
      sampleCount: samples,
      usage: RENDER_ATTACHMENT | TEXTURE_BINDING | (samples === 1 ? COPY_SRC : 0),
      viewFormats: format.endsWith('-srgb') ? [format.replace('-srgb', '')] : [],
    });
    const encoder = this.encoder();
    const black = { loadOp: 'clear', clearValue: [0, 0, 0, 1], storeOp: 'store' };
    encoder.beginRenderPass({ colorAttachments: [{ view: view(target), ...black }] }).end();
    this.submit(encoder);
    return target;
  }

  /** A texture that holds `texels`, row after row. */
  texture(label, width, height, format, texels) {
    const { TEXTURE_BINDING, COPY_DST } = GPUTextureUsage;
    const usage = TEXTURE_BINDING | COPY_DST;
    const size = [width, height];
    const texture = this.device.createTexture({ label, size, format, usage });
    const layout = { bytesPerRow: texels.length / height };
    this.device.queue.writeTexture({ texture }, texels, layout, size);
    return texture;
  }

  encoder() {
    return this.device.createCommandEncoder();
  }

  submit(encoder) {
    this.device.queue.submit([encoder.finish()]);
  }

  /** The bytes of the pixels of `texture`, of `texel` bytes each, row after row. */
  async read(texture, texel) {
    const { width, height } = texture;
    const row = width * texel;
    // The rows of a copy start at multiples of 256 bytes.
    const bytesPerRow = Math.ceil(row / 256) * 256;
    const buffer = this.device.createBuffer({
      label: 'read back',
      size: bytesPerRow * height,
      usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    });
    const encoder = this.encoder();
    encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow }, [width, height]);
    this.submit(encoder);
    await buffer.mapAsync(GPUMapMode.READ);
    const mapped = new Uint8Array(buffer.getMappedRange());
    const bytes = new Uint8Array(row * height);
    for (let y = 0; y < height; y += 1) {
      bytes.set(mapped.subarray(y * bytesPerRow, y * bytesPerRow + row), y * row);
    }
    buffer.destroy();
    return bytes;
  }
}

/** The view of the whole of `texture`, in its format. */
export function view(texture) {
  return texture.createView();
}
