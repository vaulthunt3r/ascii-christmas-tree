"""Render the original six-eight carol used by the Christmas tree. Requires NumPy and ffmpeg."""
import subprocess
from pathlib import Path

import numpy as np


RATE = 44100
EIGHTH = 0.32
# Each bar contains a chord and six eighth notes' worth of melody (MIDI pitch, length).
BARS = [
    ((50, 57, 66), [(69, 2), (66, 1), (74, 3)]),
    ((47, 54, 62), [(73, 2), (71, 1), (66, 3)]),
    ((43, 55, 62), [(67, 2), (69, 1), (71, 2), (74, 1)]),
    ((45, 57, 64), [(73, 3), (69, 3)]),
    ((50, 57, 66), [(69, 2), (66, 1), (78, 3)]),
    ((47, 54, 62), [(76, 2), (74, 1), (71, 3)]),
    ((43, 55, 62), [(74, 2), (71, 1), (67, 3)]),
    ((45, 57, 64), [(69, 5), (73, 1)]),
    ((43, 55, 62), [(74, 3), (71, 2), (67, 1)]),
    ((50, 57, 66), [(69, 2), (74, 1), (78, 3)]),
    ((52, 59, 67), [(76, 2), (74, 1), (71, 3)]),
    ((45, 57, 64), [(73, 5), (69, 1)]),
    ((47, 54, 62), [(74, 2), (73, 1), (71, 3)]),
    ((43, 55, 62), [(67, 2), (69, 1), (74, 3)]),
    ((45, 57, 64), [(76, 2), (73, 1), (69, 3)]),
    ((50, 57, 66), [(74, 6)]),
]
mix = np.zeros((round(len(BARS) * 6 * EIGHTH * RATE), 2))


def chime(beat, note, gain, pan, decay):
    t = np.arange(round(4.5 * decay * RATE)) / RATE
    phase = 2 * np.pi * 440 * 2 ** ((note - 69) / 12) * t
    tone = np.sin(phase) * np.exp(-t / decay)
    for ratio, level in [(2.00, 0.32), (3.01, 0.16), (4.19, 0.12), (6.27, 0.07)]:
        tone += level * np.sin(phase * ratio) * np.exp(-t * ratio / decay)
    tone *= gain * np.minimum(1, t / 0.009) * np.minimum(1, (t[-1] - t) / 0.08)
    # Wrap each tail into the first bar for a continuous loop.
    idx = (round(beat * EIGHTH * RATE) + np.arange(len(t))) % len(mix)
    mix[idx] += tone[:, None] * np.sqrt([1 - pan, pan])


for bar, (chord, melody) in enumerate(BARS):
    beat = bar * 6
    for offset, note in zip([0, 2, 3, 5], [*chord, chord[1] + 12]):
        chime(beat + offset, note, 0.13, 0.28, 0.83)
    for pitch, length in melody:
        chime(beat, pitch, 0.34, 0.56, 0.88)
        if length >= 3:
            chime(beat + 0.035, pitch + 12, 0.075, 0.75, 0.54)
        beat += length

mix += 0.1 * np.roll(mix[:, ::-1], round(RATE * 0.17), axis=0)
mix *= 0.52 / np.max(np.abs(mix))
output = Path(__file__).resolve().parents[2] / "assets" / "christmas-bells.m4a"
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2",
                "-i", "pipe:0", "-c:a", "aac", "-b:a", "112k", str(output)],
               input=mix.astype("<f4").tobytes(), check=True)
