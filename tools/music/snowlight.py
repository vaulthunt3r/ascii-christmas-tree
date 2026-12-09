"""Render the Christmas tree's original ambient waltz, «Свет в снегу»."""
from pathlib import Path
import subprocess

import numpy as np


RATE = 44100
BEAT = 1.25  # A slow three, 48 quarter notes per minute.
# Each bar pairs a sustained voicing with (beat, pitch) for the felt piano.
# The opening G–F–Bb returns a sixth higher in bar nine.
SCORE = [
    ((39, 55, 62, 65), [(0.5, 67), (1.5, 65), (2, 70)]),
    ((36, 55, 58, 63), [(1, 67)]),
    ((44, 55, 60, 63), [(0, 68), (1.75, 72), (2.5, 70)]),
    ((46, 53, 60, 65), [(0.5, 65)]),
    ((43, 55, 58, 63), [(0, 67), (1, 65), (2.5, 63)]),
    ((41, 56, 60, 67), [(0.5, 68), (2, 67)]),
    ((44, 55, 60, 63), [(0, 63), (1.5, 65)]),
    ((46, 53, 58, 62), [(0.5, 62)]),
    ((48, 55, 60, 63), [(0.5, 75), (1.5, 74), (2, 79)]),
    ((43, 53, 58, 62), [(1, 74), (2.5, 70)]),
    ((44, 55, 60, 63), [(0, 72), (1.75, 75), (2.5, 74)]),
    ((39, 55, 58, 65), [(0.5, 70)]),
    ((41, 53, 56, 63), [(0, 68), (1.5, 67), (2, 63)]),
    ((46, 53, 60, 65), [(0.5, 65), (2, 70)]),
    ((39, 55, 58, 62), [(0, 67), (1.5, 65)]),
    ((39, 55, 60, 63), [(0, 63)]),
]
mix = np.zeros((round(len(SCORE) * 3 * BEAT * RATE), 2))


def place(beat, signal, pan):
    start = round(beat * BEAT * RATE)
    # Notes and room reflections crossing the loop point ring into the opening.
    idx = (start + np.arange(len(signal))) % len(mix)
    mix[idx] += signal[:, None] * np.sqrt([1 - pan, pan])


for bar, (chord, phrase) in enumerate(SCORE):
    for voice, pitch in enumerate(chord):
        t = np.arange(round((3 * BEAT + 1.65) * RATE)) / RATE
        phase = 2 * np.pi * 440 * 2 ** ((pitch - 69) / 12) * t
        swell = np.sin(np.pi / 2 * np.minimum(t / 1.35, 1)) ** 2
        swell *= np.sin(np.pi / 2 * np.clip((t[-1] - t) / 1.65, 0, 1)) ** 2
        pad = np.sin(phase) + 0.36 * np.sin(phase * 1.0017 + 0.8) + 0.15 * np.sin(2 * phase)
        place(3 * bar, 0.085 * swell * pad, [0.5, 0.19, 0.72, 0.38][voice])
    for beat, pitch in phrase:
        t = np.arange(5 * RATE) / RATE
        phase = 2 * np.pi * 440 * 2 ** ((pitch - 69) / 12) * t
        piano = (np.sin(phase) + 0.22 * np.sin(phase * 1.999) * np.exp(-2 * t)
                 + 0.12 * np.sin(phase * 3.008) * np.exp(-3 * t))
        envelope = -np.expm1(-t / 0.012) * np.exp(-t / 1.18) * np.minimum(1, (t[-1] - t) / 0.35)
        place(3 * bar + beat, 0.38 * piano * envelope, 0.56)

dry = mix.copy()
for delay, level in [(0.083, 0.10), (0.211, 0.074), (0.473, 0.052), (0.797, 0.031)]:
    mix += level * np.roll(dry[:, ::-1], round(delay * RATE), axis=0)
mix *= 0.44 / np.abs(mix).max()
output = Path(__file__).resolve().parents[2] / "assets" / "snowlight.m4a"
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2",
                "-i", "pipe:0", "-metadata", "title=Свет в снегу", "-c:a", "aac", "-b:a", "112k", str(output)],
               input=mix.astype("<f4").tobytes(), check=True)
