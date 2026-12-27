// Functions that stand in for a WebGPU device's own, the browser's behind them, for the tests
// (`canvas_webgpu.rs`): they note each object made, count those that hold memory of the GPU's and
// are not destroyed, and have the browser refuse one, asked for as it never makes one.

// How the browser is asked for what it refuses, by the function that makes it.
const REFUSED = {
  createBindGroup: { entries: [] },
  // Two of one number.
  createBindGroupLayout: { entries: Array(2).fill({ binding: 0, visibility: 1, sampler: {} }) },
  createBuffer: { usage: 0 },
  createPipelineLayout: { bindGroupLayouts: Array(1000).fill(null) },
  createQuerySet: { count: 1 << 20 },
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
    // How many objects are still made before the one refused; none is, where it is undefined.
    this.through = undefined;
    // Whether the next answer about memory is that it ran out.
    this.starved = false;
    for (const name in REFUSED) {
      const own = device[name].bind(device);
      device[name] = (asked) => this.count(own(this.asked(name, asked)));
    }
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

  /** The functions called since the last time they were asked. */
  calls() {
    const { made } = this;
    this.made = [];
    return made.join(' ');
  }
}
