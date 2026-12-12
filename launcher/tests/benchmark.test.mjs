import assert from 'node:assert/strict'
import test from 'node:test'
import { BenchmarkSession } from '../src/benchmark.ts'

test('accepts only valid complete tagged batches', () => {
  const session = new BenchmarkSession()
  assert.equal(session.report(), null)
  for (const line of ['60 fps', 'OZFAOS_BENCH_V1 base_us=0,10000', 'OZFAOS_BENCH_V1 base_us=10000,', 'OZFAOS_BENCH_V1 base_us=4294967296']) assert.equal(session.ingest(line), false)
  assert.equal(session.report(), null)
  assert.ok(session.ingest('\x1b[32mINFO OZFAOS_BENCH_V1 base_us=10000,20000\x1b[0m'))
  assert.equal(session.report().baseFrames, 2)
  assert.equal(session.report().onePercentLowBaseFps, null)
})

test('aggregates multiple batches and computes exact slow-tail averages', () => {
  const session = new BenchmarkSession()
  session.ingest('OZFAOS_BENCH_V1 base_us=' + Array(990).fill(10000).join(','))
  session.ingest('OZFAOS_BENCH_V1 base_us=' + [...Array(9).fill(50000), 100000].join(','))
  const r = session.report()
  assert.equal(r.baseFrames, 1000)
  assert.equal(r.averageBaseFps, 1e9 / 10450000)
  assert.equal(r.onePercentLowBaseFps, 1e7 / 550000)
  assert.equal(r.pointOnePercentLowBaseFps, 10)
  assert.equal(r.longestFrameMs, 100)
  assert.equal(r.hitchesOver50ms, 10)
  assert.equal(r.hitchesOver100ms, 1)
  assert.equal(r.generatedFps, null)
})
