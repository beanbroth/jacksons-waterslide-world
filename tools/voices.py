"""Cuts the hole's comic voices, whistle and birds out of recordings from Wikimedia Commons, all listed in CREDITS.md.

Run as `python -I tools/voices.py <folder with the .ogg files>`. Needs ffmpeg and numpy. Writes web/audio/*.mp3
"""
import site
import subprocess
import sys
from pathlib import Path

sys.path.append(site.getusersitepackages())
import numpy as np

RATE = 44100
OUT = Path(__file__).resolve().parent.parent / 'web' / 'audio'
# Decibels the loudest quarter of a clip is brought to, and its highest peak
LOUD, PEAK = -16, -2.5
FADE_IN, FADE_OUT = 0.006, 0.07

# name: file, the parts to keep in seconds, speed at the start and at the end, lowest frequency kept
CLIPS = {
    'ow1': ('Puhpuhpuh_ouille_aie_aie', [(6.42, 7.34)], (1.45, 1.35), 150),
    'ow2': ('Wyoh_yahay', [(0.28, 1.08)], (1.5, 1.2), 150),
    'ow3': ('Wah_tah_tah_taah', [(0.10, 0.36)], (1.3, 0.85), 150),
    'ow4': ('Wyoh_yahay', [(1.94, 2.5)], (1.75, 1.3), 150),
    'oof1': ('Ouh_ouh', [(1.08, 1.34)], (1.5, 1.05), 150),
    'oof2': ('Male_grunts_jumps', [(2.14, 2.58)], (1.35, 1.0), 120),
    'oof3': ('Male_grunts_jumps', [(5.16, 5.4)], (1.6, 1.15), 120),
    'oof4': ('Pah', [(0.33, 0.58)], (1.4, 1.0), 150),
    'ugh1': ('Wyoh_yahay', [(2.9, 3.72)], (1.15, 0.8), 120),
    'ugh2': ('Ouh_ouh', [(1.34, 1.84)], (1.2, 0.75), 120),
    'ugh3': ('Mahahahiniahuhuhuhuh', [(1.3, 1.8)], (1.5, 1.0), 120),
    'whistle': ('Soft_whistle', [(2.04, 3.5)], (1.7, 0.5), 700),
    'birds': ('Budgerigar_chirping', [(0.56, 0.86), (1.44, 1.66), (2.18, 2.42), (3.08, 3.36), (0.56, 0.86)], (1.15, 1.15), 900),
}


def read(path, low):
    command = ['ffmpeg', '-v', 'error', '-i', path, '-af', f'highpass=f={low},highpass=f={low}', '-ac', '1', '-ar', str(RATE), '-f', 'f32le', '-']
    return np.frombuffer(subprocess.run(command, capture_output=True, check=True).stdout, np.float32)


def fade(x):
    start, end = int(FADE_IN * RATE), min(int(FADE_OUT * RATE), len(x) // 2)
    shape = np.ones(len(x))
    shape[:start], shape[-end:] = np.linspace(0, 1, start), np.linspace(1, 0, end) ** 2
    return x * shape


# Plays it like a tape whose speed slides from one to the other
def bend(x, first, last):
    count = int(len(x) * 2 / (first + last))
    at = np.cumsum(np.linspace(first, last, count))
    return np.interp(at[at < len(x) - 1], np.arange(len(x)), x)


def level(x):
    size = RATE // 50
    power = np.sort([np.mean(x[i:i + size] ** 2) for i in range(0, len(x) - size, size)])[::-1]
    gain = 10 ** (LOUD / 20) / np.sqrt(power[:max(len(power) // 4, 3)].mean())
    top = 10 ** (PEAK / 20)
    x = x * gain
    # Rounds off the few peaks above the top instead of turning the whole clip down
    knee = top * 0.6
    over = np.abs(x) > knee
    x[over] = np.sign(x[over]) * (knee + (top - knee) * np.tanh((np.abs(x[over]) - knee) / (top - knee)))
    return x


for name, (source, parts, (first, last), low) in CLIPS.items():
    sound = read(Path(sys.argv[1]) / f'{source}.ogg', low)
    kept = np.concatenate([fade(sound[int(a * RATE):int(b * RATE)]) for a, b in parts])
    clip = fade(level(bend(kept, first, last))).astype(np.float32)
    command = ['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(RATE), '-ac', '1', '-i', '-', '-map_metadata', '-1', '-b:a', '56k', OUT / f'{name}.mp3']
    subprocess.run(command, input=clip.tobytes(), check=True)
