// Functions that stand in for a WebGPU device's own, the browser's behind them, for the tests
// (`stand_in.rs`): they note each object made, count those that hold memory of the GPU's and are not
// destroyed, tell which the browser has collected, count the writes into textures, and have the
// browser refuse an object, asked for as it never makes one.

// How the browser is asked for what it refuses, by the function that makes it.
const REFUSED = {
  createBindGroup: { entries: [] },
  // Two of one number.
  createBindGroupLayout: { entries: Array(2).fill({ binding: 0, visibility: 1, sampler: {} }) },
  createBuffer: { usage: 0 },
  createPipelineLayout: { bindGroupLayouts: Array(1000).fill(null) },
  // Of a type that it does not know, at which it throws.
  createQuerySet: { type: 'none' },
  // Of triangles that are no strip.
  createRenderPipeline: { primitive: { stripIndexFormat: 'uint16' } },
  createSampler: { lodMinClamp: -1 },
  createShaderModule: { code: 'refused' },
  createTexture: { size: [0, 0] },
};

export class StandIn {
  /** Stands in for the functions of `device`, for the renderers made on it from now on. */
  constructor(device) {
    this.made = [];
    this.live = 0;
    this.written = 0;
    // Each object made, by the function that made it, held so that the browser may collect it.
    this.kept = [];
    // How many objects are still made before the one refused; none is, where it is undefined.
    this.through = undefined;
    // Whether the next answer about memory is that it ran out.
    this.starved = false;
    for (const name in REFUSED) {
      const own = device[name].bind(device);
      device[name] = (asked) => {
        const object = this.count(own(this.asked(name, asked)));
        this.kept.push([name, new WeakRef(object)]);
        return object;
      };
    }
    const write = device.queue.writeTexture.bind(device.queue);
    device.queue.writeTexture = (...asked) => {
      this.written += 1;
      write(...asked);
    };
    const pop = device.popErrorScope.bind(device);
    device.popErrorScope = async () => {
      const { starved } = this;
      this.starved = false;
      const answer = await pop();
      return starved ? new GPUOutOfMemoryError('refused by the test') : answer;
    };
  }

  /** What is asked of the function `name` in the place of `asked`: the same, but where refused. */
  asked(name, asked) {
    this.made.push(name);
    if (this.through === undefined) return asked;
    this.through -= 1;
    if (this.through >= 0) return asked;
    this.through = undefined;
    this.starved = this.memory;
    return { ...asked, ...REFUSED[name] };
  }

  count(object) {
    if (object.destroy) {
      const destroy = object.destroy.bind(object);
      this.live += 1;
      object.destroy = () => {
        this.live -= 1;
        destroy();
      };
    }
    return object;
  }

  /**
   * Has the browser refuse the object made after `through` others: for its description, or, where
   * `memory`, because the memory ran out, by an answer that this gives in the browser's place.
   */
  refuse(through, memory) {
    this.through = through;
    this.memory = memory;
  }

  /** The functions that made what the browser still keeps, though nothing uses it, by name. */
  async uncollected() {
    // An object may be held until the page has turned a few times.
    for (let turn = 0; turn < 5; turn += 1) {
      await new Promise((resolve) => setTimeout(resolve, 20));
      globalThis.gc();
    }
    const kept = this.kept.filter(([, object]) => object.deref());
    return kept.map(([name]) => name).join(' ');
  }

  /** The functions called since the last time they were asked. */
  calls() {
    const { made } = this;
    this.made = [];
    return made.join(' ');
  }
}
