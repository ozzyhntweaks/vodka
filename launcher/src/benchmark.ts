// Session-local title-frame measurements, independent of frame generation.
export class BenchmarkSession {
  private histogram = new Map<number, number>()
  private frames = 0
  private totalUs = 0
  private longest = 0
  private hitches50 = 0
  private hitches100 = 0

  ingest(text: string): boolean {
    const line = text.replace(/\x1b\[[0-9;]*m/g, '')
    const match = /\bOZFAOS_BENCH_V1 base_us=([0-9,]+)\s*$/.exec(line)
    if (!match) return false
    const samples = match[1].split(',').map(Number)
    if (samples.some(v => !Number.isSafeInteger(v) || v <= 0 || v > 0xffffffff)) return false
    for (const us of samples) {
      this.histogram.set(us, (this.histogram.get(us) ?? 0) + 1)
      this.frames++
      this.totalUs += us
      this.longest = Math.max(this.longest, us)
      if (us >= 50000) this.hitches50++
      if (us >= 100000) this.hitches100++
    }
    return true
  }

  report() {
    if (!this.frames) return null
    const sorted = [...this.histogram].sort((a, b) => b[0] - a[0])
    const low = (fraction: number, minimum: number): number | null => {
      if (this.frames < minimum) return null
      const count = Math.ceil(this.frames * fraction)
      let remaining = count
      let sum = 0
      for (const [us, n] of sorted) {
        const take = Math.min(n, remaining)
        sum += us * take
        remaining -= take
        if (!remaining) break
      }
      return 1e6 * count / sum
    }
    return {
      baseFrames: this.frames,
      sampledSeconds: this.totalUs / 1e6,
      averageBaseFps: 1e6 * this.frames / this.totalUs,
      onePercentLowBaseFps: low(0.01, 100),
      pointOnePercentLowBaseFps: low(0.001, 1000),
      longestFrameMs: this.longest / 1000,
      hitchesOver50ms: this.hitches50,
      hitchesOver100ms: this.hitches100,
      generatedFps: null,
    }
  }
}
