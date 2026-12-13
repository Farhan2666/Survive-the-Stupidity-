#!/usr/bin/env python3
"""Original STS arcade score and sound cues. No samples, downloads or dependencies."""
import argparse
from array import array
import hashlib
import json
import math
from pathlib import Path
import random
import sys
import wave

RATE = 22050
TAU = math.tau
BEAT = 60 / 128
CHORDS = ((50, 53, 57, 62), (46, 50, 53, 58),
          (48, 52, 55, 60), (45, 49, 52, 57))
MELODY = ((74, 77, 81, 77, 74, 69, 72, 73),
          (74, 77, 82, 81, 77, 74, 70, 72),
          (76, 79, 84, 79, 76, 72, 74, 76),
          (73, 76, 81, 85, 81, 76, 73, 69),
          (74, 77, 81, 86, 84, 81, 77, 76),
          (77, 82, 86, 82, 81, 77, 74, 72),
          (76, 79, 84, 88, 84, 79, 76, 74),
          (73, 76, 81, 85, 81, 76, 73, 69))


def hz(note):
    return 440 * 2 ** ((note - 69) / 12)


def mix(buf, start, length, f0, f1, gain, voice, seed=0):
    offset = round(start * RATE)
    count = min(round(length * RATE), len(buf) - offset)
    if count <= 1:
        return
    rng = random.Random(seed)
    previous = 0.0
    for i in range(count):
        t = i / RATE
        # Integrated frequency sweep; smooth start/end, no discontinuous square wave.
        phase = TAU * (f0 * t + (f1 - f0) * t * t / (2 * length))
        s = math.sin(phase)
        if voice == "lead":
            s = .65*s + .23*math.sin(2*phase) + .12*math.sin(3*phase)
        elif voice == "bass":
            s = .75*s + .25*math.sin(2*phase)
        elif voice == "pluck":
            s = (.72*s + .28*math.sin(3*phase)) * math.exp(-5*t/length)
        elif voice == "noise":
            n = rng.uniform(-1, 1)
            s, previous = .5*(n-previous), n
            s *= math.exp(-5*t/length)
        elif voice == "kick":
            s *= math.exp(-5*t/length)
        env = min(1.0, i / max(1, RATE*.007),
                  (count-1-i) / max(1, RATE*.028))
        buf[offset+i] += gain * s * env


def music():
    out = [0.0] * round(32 * BEAT * RATE)
    for bar in range(8):
        chord = CHORDS[bar % 4]
        origin = bar * 4 * BEAT
        for eighth, note in enumerate(MELODY[bar]):
            pos = origin + eighth*BEAT/2
            mix(out, pos, BEAT*.42, hz(note), hz(note), .15, "lead")
            mix(out, pos, BEAT*.38, hz(chord[eighth % 4]+12),
                hz(chord[eighth % 4]+12), .095, "pluck")
            mix(out, pos, .07, 0, 0, .08, "noise", bar*8+eighth)
        for beat in range(4):
            pos = origin + beat*BEAT
            note = chord[0]-12 if beat % 2 == 0 else chord[2]-12
            mix(out, pos, BEAT*.85, hz(note), hz(note), .21, "bass")
            if beat in (0, 2):
                mix(out, pos, .15, 130, 44, .24, "kick")
            else:
                mix(out, pos, .12, 0, 0, .17, "noise", 100+bar*4+beat)
    return out


# Each cue is (duration seconds, [(start, length, start Hz, end Hz, gain, voice)]).
CUES = {
    "ui_select": (.16, [(0,.14,540,810,.33,"pluck")]),
    "weapon_fire": (.13, [(0,.11,720,260,.25,"lead"),(0,.045,0,0,.07,"noise")]),
    "enemy_hit": (.16, [(0,.12,160,85,.28,"bass"),(0,.09,0,0,.14,"noise")]),
    "player_hurt": (.31, [(0,.26,320,95,.3,"bass"),(0,.12,0,0,.19,"noise")]),
    "xp_pickup": (.19, [(0,.08,740,880,.23,"pluck"),(.075,.10,1047,1319,.24,"pluck")]),
    "dash": (.25, [(0,.20,260,900,.19,"lead"),(0,.19,0,0,.19,"noise")]),
    "level_up": (.62, [(i*.12,.18,hz(n),hz(n),.24,"lead") for i,n in enumerate((62,65,69,74,81))]),
    "ultimate": (.90, [(0,.35,180,880,.25,"lead"),(.27,.5,130,46,.35,"kick"),(.30,.45,0,0,.19,"noise")]),
    "boss_warning": (1.15, [(i*.30,.24,196,145,.30,"bass") for i in range(3)]),
    "victory": (1.50, [(i*.22,.32,hz(n),hz(n),.25,"lead") for i,n in enumerate((62,65,69,74,77,81))]),
    "defeat": (.95, [(i*.20,.30,hz(n),hz(n)-15,.26,"bass") for i,n in enumerate((65,64,62,57))]),
}


def write_wav(path, samples):
    peak = max(abs(x) for x in samples)
    if peak <= .01 or not math.isfinite(peak):
        raise ValueError(f"Silent or invalid asset: {path.name}")
    scale = min(1.0, .92 / peak)
    pcm = array("h", (round(x*scale*32767) for x in samples))
    if sys.byteorder != "little":
        pcm.byteswap()
    with wave.open(str(path), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(RATE)
        wav.writeframes(pcm.tobytes())


def generate(output):
    output.mkdir(parents=True, exist_ok=True)
    tracks = {"bgm_republic_absurdia": music()}
    for name, (duration, layers) in CUES.items():
        buf = [0.0]*round(duration*RATE)
        for i, layer in enumerate(layers):
            mix(buf, *layer, seed=i+321)
        tracks[name] = buf
    records = []
    for name, samples in tracks.items():
        path = output / (name+".wav")
        write_wav(path, samples)
        with wave.open(str(path), "rb") as wav:
            assert (wav.getnchannels(), wav.getsampwidth(), wav.getframerate()) == (1, 2, RATE)
            assert wav.getnframes() == len(samples)
            pcm = array("h")
            pcm.frombytes(wav.readframes(wav.getnframes()))
            if sys.byteorder != "little":
                pcm.byteswap()
            assert pcm[0] == pcm[-1] == 0
            assert 327 < max(abs(x) for x in pcm) <= 30146
        records.append({"file": path.name, "samples": len(samples), "sample_rate": RATE,
                        "loop": name.startswith("bgm_"),
                        "sha256": hashlib.sha256(path.read_bytes()).hexdigest()})
    (output/"audio_manifest.json").write_text(json.dumps(records, indent=2)+"\n", encoding="utf-8")
    print(f"Prepared and verified {len(records)} original WAVs")
    return records


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    records = generate(args.output)
    if args.self_test:
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            assert records == generate(Path(tmp)), "Audio rendering is not reproducible"
        assert len(records) == 12
        assert records[0]["samples"] == 15*RATE
        print("Deterministic audio checks passed")


if __name__ == "__main__":
    main()
