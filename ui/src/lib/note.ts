const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];

export interface NoteInfo {
  name: string;
  octave: number;
  cents: number;
  midi: number;
}

export function freqToNote(f: number): NoteInfo | null {
  if (!isFinite(f) || f <= 0) return null;
  const midiFloat = 69 + 12 * Math.log2(f / 440);
  const midi = Math.round(midiFloat);
  const name = NAMES[((midi % 12) + 12) % 12];
  const octave = Math.floor(midi / 12) - 1;
  const cents = Math.round(1200 * Math.log2(f / (440 * Math.pow(2, (midi - 69) / 12))));
  return { name, octave, cents, midi };
}
