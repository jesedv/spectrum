let audioCtx: AudioContext | null = null;

export function getAudioContext(): AudioContext {
  if (!audioCtx) {
    audioCtx = new AudioContext();
  }
  if (audioCtx.state === 'suspended') {
    void audioCtx.resume();
  }
  return audioCtx;
}

export async function decodeFile(file: File): Promise<{ signal: Float32Array; sr: number; duration: number }> {
  const buf = await file.arrayBuffer();
  const ctx = getAudioContext();
  const audioBuf = await ctx.decodeAudioData(buf);
  const sr = audioBuf.sampleRate;
  const ch = audioBuf.getChannelData(0);
  const signal = new Float32Array(ch.length);
  signal.set(ch);
  return { signal, sr, duration: ch.length / sr };
}

export interface Recorder {
  start: () => Promise<void>;
  stop: () => { signal: Float32Array; sr: number };
}

export function createRecorder(): Recorder {
  let ctx: AudioContext | null = null;
  let stream: MediaStream | null = null;
  let node: ScriptProcessorNode | null = null;
  let source: MediaStreamAudioSourceNode | null = null;
  const chunks: Float32Array[] = [];

  return {
    async start() {
      ctx = getAudioContext();
      stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true } });
      source = ctx.createMediaStreamSource(stream);
      const bufferSize = 8192;
      node = ctx.createScriptProcessor(bufferSize, 1, 1);
      node.onaudioprocess = (e) => {
        const data = e.inputBuffer.getChannelData(0);
        chunks.push(new Float32Array(data));
      };
      source.connect(node);
      node.connect(ctx.destination);
    },
    stop() {
      node?.disconnect();
      source?.disconnect();
      stream?.getTracks().forEach((t) => t.stop());
      const total = chunks.reduce((s, c) => s + c.length, 0);
      const signal = new Float32Array(total);
      let off = 0;
      for (const c of chunks) {
        signal.set(c, off);
        off += c.length;
      }
      chunks.length = 0;
      return { signal, sr: ctx?.sampleRate ?? 44100 };
    }
  };
}

export function synthTone(sr: number, seconds: number): { signal: Float32Array; sr: number } {
  const n = Math.floor(sr * seconds);
  const signal = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const t = i / sr;
    const glide = 110 * Math.pow(2, 4 * t / seconds);
    const vib = 6 * Math.sin(2 * Math.PI * 5 * t);
    const f = glide + vib;
    const env = Math.min(1, Math.min(t / 0.02, (seconds - t) / 0.1));
    const partial = 0.7 * Math.sin(2 * Math.PI * f * t) + 0.3 * Math.sin(2 * Math.PI * 2 * f * t);
    signal[i] = partial * env;
  }
  return { signal, sr };
}

export function playSignal(signal: Float32Array, sr: number): Promise<void> {
  const ctx = getAudioContext();
  const buf = ctx.createBuffer(1, signal.length, sr);
  buf.copyToChannel(new Float32Array(signal), 0);
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.connect(ctx.destination);
  src.start();
  return new Promise((resolve) => {
    src.onended = () => resolve();
  });
}
