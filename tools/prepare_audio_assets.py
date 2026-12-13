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


# Combat cues are keyed to the Art event mask, not the selected character.
# Each pair has a distinct timbre and launch/impact envelope.
CUES.update({
    "palm_launch": (.24, [(0,.21,220,90,.28,"bass"),(0,.15,0,0,.18,"noise")]),
    "palm_impact": (.32, [(0,.26,145,42,.36,"kick"),(.025,.23,0,0,.22,"noise")]),
    "paper_launch": (.17, [(0,.13,1100,420,.16,"pluck"),(.025,.11,0,0,.22,"noise")]),
    "paper_impact": (.15, [(0,.10,640,240,.19,"pluck"),(0,.085,0,0,.28,"noise")]),
    "banana_launch": (.28, [(0,.13,480,900,.20,"lead"),(.12,.14,900,390,.18,"lead")]),
    "banana_impact": (.24, [(0,.10,420,150,.28,"pluck"),(.08,.14,720,300,.15,"pluck")]),
    "oil_launch": (.30, [(0,.26,190,410,.26,"bass"),(.045,.19,0,0,.12,"noise")]),
    "oil_impact": (.35, [(0,.25,170,68,.27,"bass"),(.07,.25,0,0,.24,"noise"),(.13,.14,230,100,.13,"pluck")]),
    "mini_launch": (.22, [(0,.10,550,880,.23,"pluck"),(.09,.11,900,660,.20,"lead")]),
    "mini_impact": (.20, [(0,.14,360,150,.25,"pluck"),(.055,.12,0,0,.13,"noise")]),
    "meteor_launch": (.50, [(0,.45,850,150,.22,"lead"),(0,.40,0,0,.13,"noise")]),
    "meteor_impact": (.48, [(0,.42,180,38,.38,"kick"),(.025,.36,0,0,.30,"noise")]),
    "blade_launch": (.26, [(0,.22,1800,720,.15,"lead"),(.03,.18,0,0,.21,"noise")]),
    "blade_impact": (.19, [(0,.16,1500,500,.23,"pluck"),(.025,.13,780,340,.14,"lead")]),
    "lightning_launch": (.21, [(0,.18,1900,360,.22,"lead"),(0,.17,0,0,.25,"noise")]),
    "lightning_impact": (.25, [(0,.18,2500,220,.20,"lead"),(.02,.19,0,0,.32,"noise")]),
    "drone_launch": (.23, [(0,.10,1250,750,.20,"lead"),(.10,.12,1050,1300,.19,"pluck")]),
    "drone_impact": (.18, [(0,.12,950,330,.21,"pluck"),(.025,.10,0,0,.19,"noise")]),
    "bike_launch": (.47, [(0,.42,65,260,.30,"bass"),(.06,.35,125,310,.17,"lead")]),
    "bike_impact": (.39, [(0,.31,110,35,.37,"kick"),(.03,.28,0,0,.27,"noise"),(.07,.22,380,110,.17,"bass")]),
})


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
        assert len(records) == 32
        assert len({r["sha256"] for r in records}) == len(records), "Duplicate audio payload"
        for art in ("palm", "paper", "banana", "oil", "mini", "meteor", "blade", "lightning", "drone", "bike"):
            for kind in ("launch", "impact"):
                assert f"{art}_{kind}" in CUES
        assert records[0]["samples"] == 15*RATE
        print("Deterministic audio checks passed")


if __name__ == "__main__":
    main()
