"""Synthesize a looping stereo winter forest with NumPy and ffmpeg."""
from pathlib import Path
import subprocess

import numpy as np


RATE = 32000
SECONDS = 48
rng = np.random.default_rng(2412)
n = RATE * SECONDS
phase = 2 * np.pi * np.arange(n) / n
hz = np.fft.rfftfreq(n, 1 / RATE)


def wind_band(low, high):
    # Filtering one circular noise buffer keeps the wind continuous across the loop.
    spectrum = np.fft.rfft(rng.standard_normal(n))
    spectrum *= (1 - np.exp(-(hz / low) ** 2)) * np.exp(-(hz / high) ** 2)
    wind = np.fft.irfft(spectrum, n)
    return wind / wind.std()


gust = 0.66 + 0.21 * np.sin(2 * phase) + 0.13 * np.sin(5 * phase + 1.1)
shared = gust * wind_band(70, 370)
channels = []
for shift in (0.0, 0.85):
    needles = (0.5 + 0.32 * np.sin(3 * phase + shift) + 0.15 * np.cos(7 * phase + shift))
    channels.append(shared + 0.44 * gust * wind_band(200, 1200) + 0.27 * needles * wind_band(1450, 5100))
mix = np.column_stack(channels)

# Small spills of snow from branches, each preceded by a short wooden creak.
for second, pan in [(7.4, 0.2), (23.1, 0.76), (39.6, 0.4)]:
    t = np.arange(int(1.8 * RATE)) / RATE
    creak = np.sin(2 * np.pi * (310 * t - 110 * t**2) + 1.4 * np.sin(2 * np.pi * 27 * t))
    creak *= 0.55 * (1 - np.exp(-t * 36)) * np.exp(-t * 11)
    snow = np.convolve(rng.standard_normal(len(t)), np.ones(7) / 7, mode="same")
    u = np.maximum(0, t - 0.18)
    spill = snow * (1 - np.exp(-u * 8)) * np.exp(-u * 2.9)
    start = round(second * RATE)
    mix[start:start + len(t)] += (creak + 2.8 * spill)[:, None] * np.sqrt([1 - pan, pan])

mix *= 0.35 / np.max(np.abs(mix))
output = Path(__file__).resolve().parents[2] / "assets" / "winter-forest.m4a"
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2",
                "-i", "pipe:0", "-c:a", "aac", "-b:a", "112k", str(output)],
               input=mix.astype("<f4").tobytes(), check=True)
