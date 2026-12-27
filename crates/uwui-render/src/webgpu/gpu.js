// The calls to WebGPU that `uwui_render::webgpu` makes (`webgpu.rs`, whose documentation is the
// contract). Rust decides what is drawn, in which order, and when memory is used again; it gives
// numbers and bytes, and each canvas is recorded here in one call. Nothing checks this file's types
// but the tests that run in a browser (`tests/canvas_webgpu.rs`, `tests/drawing_webgpu.rs`), which
// call each of its functions.
//
// WebGPU gives an object at once, and says later whether it is valid: `watch` asks. What is refused
// waits until Rust asks for it, in `heard` for a canvas (`refusal`), in a page of the glyphs' atlas
// for that page.

// Where the store starts in the buffer of a draw, after the frame's values: the largest alignment
// that WebGPU lets a device ask of either.
const STORE_OFFSET = 256;

// The colors come multiplied by their alpha.
const OVER = { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' };

// Notes in `heard` that `device` is lost, once it is. A function apart: what `lost` calls is kept as
// long as the device lives, with all that the function around it holds, a renderer otherwise.
function hearLoss(device, heard) {
  device.lost.then(({ message }) => {
    heard.lost = { kind: 'lost', label: 'canvas', message };
  });
}

/** What draws canvases into targets of one format, on the device that the host lends. */
export class Gpu {
  /**
   * `format` is the name of the targets' format, `shader` the canvas's, in WGSL. Throws where the
   * device lacks what the canvas needs, or is no device.
   */
  constructor(device, format, shader) {
    // A browser that knows no compatibility level names one limit for all the stages.
    const { maxStorageBuffersInVertexStage: vertex, maxStorageBuffersPerShaderStage: any } =
      device.limits;
    if ((vertex ?? any) === 0) {
      throw new Error(
        'the canvas needs core WebGPU, and the device, of the compatibility level, gives the ' +
          'vertex stage no storage buffer',
      );
    }
    this.device = device;
    // The largest target that the device draws into, in pixels a side.
    this.largest = device.limits.maxTextureDimension2D;
    this.format = format;
    // Drawn into without the sRGB encoding that the GPU would add: the shader encodes the colors,
    // so that they mix as sRGB values.
    this.unencoded = format.replace('-srgb', '');
    // The errors heard and not told yet: the loss of the device, then one for each object's label.
    this.heard = {};
    hearLoss(device, this.heard);
    this.over = this.watch('canvas', 'pipeline', () => {
      const { VERTEX, FRAGMENT } = GPUShaderStage;
      this.module = device.createShaderModule({ label: 'canvas', code: shader });
      this.frames = device.createBindGroupLayout({
        label: 'canvas frame',
        entries: [
          { binding: 0, visibility: VERTEX | FRAGMENT, buffer: { type: 'uniform' } },
          { binding: 1, visibility: VERTEX | FRAGMENT, buffer: { type: 'read-only-storage' } },
        ],
      });
      this.images = device.createBindGroupLayout({
        label: 'canvas image',
        entries: [
          { binding: 0, visibility: FRAGMENT, texture: {} },
          { binding: 1, visibility: FRAGMENT, sampler: {} },
        ],
      });
      this.layout = device.createPipelineLayout({
        label: 'canvas',
        bindGroupLayouts: [this.frames, this.images],
      });
      this.sampler = device.createSampler({
        label: 'canvas',
        magFilter: 'linear',
        minFilter: 'linear',
      });
      // The groups of the images drawn, each as long as its view lives: a steady frame makes none.
      this.groups = new WeakMap();
      // Named to the shader for the items that read no image: WebGPU asks for one wherever a
      // pipeline may read it.
      this.blank = device.createTexture({
        label: 'canvas blank',
        size: [1, 1],
        format: 'rgba8unorm',
        usage: GPUTextureUsage.TEXTURE_BINDING,
      });
      this.none = this.image(this.blank.createView());
      return this.pipeline('canvas', { color: OVER, alpha: OVER });
    });
    if (device.features.has('timestamp-query')) this.timePasses();
  }

  /** Makes what times the passes. Canvases are drawn untimed where the browser refuses it. */
  timePasses() {
    const { device } = this;
    const untimed = () => {
      this.times?.destroy();
      this.resolved?.destroy();
      this.times = undefined;
      this.resolved = undefined;
    };
    const make = () => {
      // One pair for all draws: each copies its own out before the next writes them.
      this.times = device.createQuerySet({ label: 'canvas', type: 'timestamp', count: 2 });
      this.resolved = device.createBuffer({
        label: 'canvas timestamps',
        size: 16,
        usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC,
      });
    };
    try {
      this.watch('canvas timestamps', 'other', make, untimed);
    } catch {
      // A browser may say that it has the feature, and know no query of its type.
      untimed();
    }
  }

  /**
   * What `make` makes. The browser says later whether it refused it: `refused` is then given what
   * it said, as memory that ran out or as an error of the kind `kind`. Where it is not given, that
   * waits in `heard`, under `label`.
   */
  watch(label, kind, make, refused = (refusal) => (this.heard[label] = refusal)) {
    const { device } = this;
    device.pushErrorScope('validation');
    device.pushErrorScope('internal');
    device.pushErrorScope('out-of-memory');
    try {
      return make();
    } finally {
      // The last scope opened is the first closed.
      const said = [device.popErrorScope(), device.popErrorScope(), device.popErrorScope()];
      Promise.all(said).then(
        ([memory, internal, validation]) => {
          // Memory first: what is made from an object that no memory holds is refused too.
          const error = memory ?? internal ?? validation;
          if (error) refused({ kind: memory ? 'memory' : kind, label, message: error.message });
        },
        // The specification has a lost device answer that nothing was refused, and say its loss by
        // `lost`. A browser that refuses to answer says no more.
        () => {},
      );
    }
  }

  /** A pipeline of the canvas, whose items mix with what lies under them as `blend` says. */
  pipeline(label, blend) {
    const { module, layout, unencoded } = this;
    return this.device.createRenderPipeline({
      label,
      layout,
      vertex: { module, entryPoint: 'vs_main' },
      fragment: { module, entryPoint: 'fs_main', targets: [{ format: unencoded, blend }] },
    });
  }

  /** The group that names `image` to the shader: a view, or a page of the glyphs' atlas. */
  image(image) {
    const view = image instanceof Page ? image.view : image;
    let group = this.groups.get(view);
    if (!group) {
      group = this.device.createBindGroup({
        label: 'canvas image',
        layout: this.images,
        entries: [
          { binding: 0, resource: view },
          { binding: 1, resource: this.sampler },
        ],
      });
      this.groups.set(view, group);
    }
    return group;
  }

  /**
   * Why no canvas can be drawn now, of what was heard by now; undefined where nothing was. A device
   * lost and a pipeline refused stay so, that of windows for the canvases that need it (`replaces`)
   * alone. A draw's memory refused is said once: the next draw asks for it again.
   */
  refusal(replaces) {
    const { heard } = this;
    const windows = replaces ? heard['canvas replacing'] : undefined;
    const lasting = heard.lost ?? heard.canvas ?? windows;
    if (lasting) return lasting;
    const once = heard['canvas items'];
    heard['canvas items'] = undefined;
    return once;
  }

  /**
   * Writes the width of the target `texture`, its height and its samples a pixel in `said`. Returns
   * its format where it is not the renderer's. Throws where it is no texture.
   */
  target(texture, said) {
    said[0] = texture.width;
    said[1] = texture.height;
    said[2] = texture.sampleCount;
    if (!texture.format) throw new TypeError(`the target is no texture: ${texture}`);
    return texture.format === this.format ? undefined : texture.format;
  }

  /**
   * Records a canvas into `encoder`, in a pass of its own over `texture`, which reads `memory`.
   * `values` are the frame's, `store` its items'; `clear` is the color that the target is cleared
   * with first, or empty; `runs` holds four numbers for each draw: its first vertex, how many it
   * has, the place of its image among `images`, views and pages, counted from 1, or 0, and 1 if its
   * items replace what lies under them, or 0.
   */
  draw(encoder, texture, memory, values, store, clear, runs, images) {
    const { queue } = this.device;
    queue.writeBuffer(memory.buffer, 0, values);
    queue.writeBuffer(memory.buffer, STORE_OFFSET, store);
    // What a host gives wrong throws here at the latest, before anything is recorded.
    const groups = [this.none, ...images.map((image) => this.image(image))];
    // Its last times may still be on their way back: this draw is then not timed.
    memory.timed = this.times && memory.ticks?.mapState === 'unmapped';
    const view = texture.createView({
      format: this.unencoded,
      mipLevelCount: 1,
      arrayLayerCount: 1,
    });
    const pass = encoder.beginRenderPass({
      label: 'canvas',
      colorAttachments: [
        {
          view,
          loadOp: clear.length ? 'clear' : 'load',
          clearValue: clear.length ? [...clear] : undefined,
          storeOp: 'store',
        },
      ],
      timestampWrites: memory.timed
        ? { querySet: this.times, beginningOfPassWriteIndex: 0, endOfPassWriteIndex: 1 }
        : undefined,
    });
    pass.setBindGroup(0, memory.group);
    for (let run = 0; run < runs.length; run += 4) {
      const [first, count, image, replaces] = runs.subarray(run, run + 4);
      // Made at the first canvas that draws a window: a program that draws none does not pay for
      // it.
      if (replaces) {
        this.replacing ??= this.watch('canvas replacing', 'pipeline', () =>
          this.pipeline('canvas replacing', undefined),
        );
      }
      pass.setPipeline(replaces ? this.replacing : this.over);
      pass.setBindGroup(1, groups[image]);
      pass.draw(count, 1, first);
    }
    pass.end();
    if (memory.timed) {
      encoder.resolveQuerySet(this.times, 0, 2, this.resolved, 0);
      encoder.copyBufferToBuffer(this.resolved, 0, memory.ticks, 0, 16);
    }
  }

  /** Gives back the memory of the GPU's at once, rather than when the browser collects it. */
  destroy() {
    this.blank.destroy();
    this.times?.destroy();
    this.resolved?.destroy();
  }
}

/** What one draw reads: a buffer of the frame's values and of the store, and the group of both. */
export class Memory {
  /** Memory for a store of `size` bytes, of the renderer `gpu`. */
  constructor(gpu, size) {
    const { device } = gpu;
    const { UNIFORM, STORAGE, COPY_DST, MAP_READ } = GPUBufferUsage;
    const label = 'canvas items';
    this.refused = false;
    const make = () => {
      const buffer = device.createBuffer({
        label,
        size: STORE_OFFSET + size,
        usage: UNIFORM | STORAGE | COPY_DST,
      });
      this.buffer = buffer;
      this.group = device.createBindGroup({
        label,
        layout: gpu.frames,
        entries: [
          { binding: 0, resource: { buffer, size: STORE_OFFSET } },
          { binding: 1, resource: { buffer, offset: STORE_OFFSET, size } },
        ],
      });
      if (gpu.times) {
        this.ticks = device.createBuffer({ label, size: 16, usage: MAP_READ | COPY_DST });
      }
    };
    gpu.watch(label, 'other', make, (refusal) => {
      this.refused = true;
      gpu.heard[label] = refusal;
    });
  }

  /**
   * How long the GPU took for a draw that read this memory, in nanoseconds; undefined where that is
   * not known. Asked once the last draw that reads it is finished: its own time is on its way from
   * then on, and what is given is that of the draw before, come back since.
   */
  time() {
    const { nanoseconds, ticks } = this;
    this.nanoseconds = undefined;
    if (this.timed && !this.refused) {
      this.timed = false;
      const come = () => {
        const [start, end] = new BigUint64Array(ticks.getMappedRange());
        ticks.unmap();
        // The browser rounds both, and a GPU may start its count again between them. Nothing wrote
        // them where the frame was refused.
        if (start && end >= start) this.nanoseconds = Number(end - start);
      };
      // Where the memory was given back since, or the device is lost, no time comes.
      ticks.mapAsync(GPUMapMode.READ).then(come).catch(() => {});
    }
    return nanoseconds;
  }

  /** Gives the memory back, once the GPU has finished what was submitted that reads it. */
  destroy() {
    this.buffer.destroy();
    this.ticks?.destroy();
  }
}

/** A page of the glyphs' atlas: a texture that a canvas reads as an image. */
export class Page {
  /**
   * A page of `side` texels a side, which holds nothing: of colors encoded as sRGB where `color`,
   * else of coverage, for the renderer `gpu`.
   */
  constructor(gpu, side, color) {
    this.gpu = gpu;
    this.side = side;
    this.color = color;
    // What the browser said against its texture, if it did.
    this.refusal = undefined;
    this.make(() => {});
  }

  /** Gives it a new texture, which `fill` fills. */
  make(fill) {
    const { gpu, side, color } = this;
    const { TEXTURE_BINDING, COPY_SRC, COPY_DST } = GPUTextureUsage;
    const label = color ? "glyphs' atlas, colors" : "glyphs' atlas, coverage";
    const make = () => {
      this.texture = gpu.device.createTexture({
        label,
        size: [side, side],
        format: color ? 'rgba8unorm-srgb' : 'r8unorm',
        usage: TEXTURE_BINDING | COPY_SRC | COPY_DST,
      });
      this.view = this.texture.createView();
      fill();
    };
    gpu.watch(label, 'other', make, (refusal) => {
      // The first is the cause: what is copied from a texture refused is refused too.
      this.refusal ??= refusal;
    });
  }

  /**
   * Writes the glyph `texels`, row after row, in the region at `x` and `y`: what is submitted from
   * now on reads it.
   */
  write(x, y, width, height, texels) {
    const { texture, gpu } = this;
    const layout = { bytesPerRow: texels.length / height };
    gpu.device.queue.writeTexture({ texture, origin: [x, y] }, texels, layout, [width, height]);
  }

  /**
   * Goes on with another texture that holds the same, for what was recorded and is not submitted
   * reads this one: what is written from now on would show there. Gives back a page that holds this
   * one.
   */
  renew() {
    const { gpu, side } = this;
    const { device } = gpu;
    const before = Object.assign(Object.create(Page.prototype), this);
    this.make(() => {
      const encoder = device.createCommandEncoder({ label: "glyphs' atlas" });
      const copied = { texture: before.texture };
      encoder.copyTextureToTexture(copied, { texture: this.texture }, [side, side]);
      device.queue.submit([encoder.finish()]);
    });
    return before;
  }

  /** Gives its memory back, once what was recorded that reads it is submitted. */
  destroy() {
    this.texture.destroy();
  }
}

/** What `error`, thrown by one of the functions above, says. */
export function said(error) {
  return String(error);
}
