# Avatar motion rework: QA candidate 01 (not production)
Baseline: dev/roguelite-core 2b7f5ac9cb126d8dd2f661f08ef0b106ecb29bfc. Android CI run 49092859831 passed; all-five actual embedded walk atlas artifact 16667520934 was inspected locally. Verified archive index artifact 16666424014 confirms Batch 03 has genuine walk sheets only for Gemoy and Lurus; the other three have pose sheets. No original archives or golden assets changed.

## Findings
- Renderer uses nearest-filtered atlas cells, N NE E SE S SW W NW, 128x128, anchor (64,120), 80 ms. Clock advances while moving; resets to frame zero on idle. No static portrait fallback in normal walk_cell path. Fixed playback cadence is not tied to traveled distance; actual speed/foot sliding remains device QA.
- Existing 16-slot generated walks for each of Mas Pisang, Bang Migas, Si Traktor contain 15 distinct pixel frames per direction. The _stride routine uses a static pose, limited arm shifts, and scanline leg warps; the uniqueness guard accepts as few as eight distinct frames. Rear diagonals are derived from N/E. This accounts for visibly stiff torso and arms.
- Local draft retargets actual 15 moving Lurus body poses per direction, retains original target heads and garment references and derives NE/NW ear silhouette from the actual donor pose. This is an offline candidate, not independently hand-drawn final art.
- Pixel audit: 15/15 unique cells for each of 24 target directions; all nontransparent lower bounds Y=119. Mean changed pixels in Y65..92 per adjacent frame across eight directions: Lurus 1164, Gemoy 1729; Mas 476 -> 1132, Bang 540 -> 1200, Traktor 591 -> 1251. Difference count is a motion diagnostic, not a quality score.
- Local visual comparison showed more substantial limb motion, but collar/crest/garment and silhouette consistency still need hand polish. Do NOT replace runtime atlases or claim visual parity. No run, cast, special, hit, death or device validation performed.

## Reproduce the candidate and GIF package
Run the following from repo root on the unchanged baseline assets. Offline QA needs Pillow 12.3.0 and NumPy 2.3.5; these are NOT new game dependencies.

    python3 tools/prepare_character_assets.py --draft-reference --output /tmp/sts-walk-baseline
    python3 -m pip install Pillow==12.3.0 numpy==2.3.5
    python3 tools/avatar_rework_candidate.py --source /tmp/sts-walk-baseline --output /tmp/sts-walk-candidate
    python3 tools/avatar_rework_qa.py --source /tmp/sts-walk-baseline --candidate /tmp/sts-walk-candidate --output /tmp/sts-walk-review

Expected: three transparent 1920x1024 sheets, per-character atlas JSON, five GIFs, before/after all-five GIFs and pixel audit JSON. GIFs normalize one full walk cycle to 1.20 seconds; this is comparison playback, not an actual gameplay speed test. The two references are only read. Candidate 15-frame sheets would require matching renderer count and regression updates before integration.

## Gate and handoff
Asset division: hand-correct original clothing and distinct anatomical poses and confirm visual loop quality in all eight directions. Game Development: only after approval, wire validated atlas metadata, match counts, handle idle transition and speed/stride matching; use original skill/event contracts, add states without gameplay changes. QA: compare in Android at actual 64px display, screen-record same direction/velocity, check pivots, sliding, FPS and touch. Keep golden PNGs byte-identical, keep main unchanged. No final visual asset committed until these gates pass.

## Polish v2 — development integration
Polished collar, garment, insignia and alpha seams. Local QA: 15 distinct frames per direction, 360 cells total, Y119, one connected silhouette, at most two enclosed transparent pixels. Default loader generates the three new sheets and validates decoded SHA-256 against reviewed pixels; Rust counts match 15. Pinned Python packages are build-time only. Device QA and other animation states remain pending. Use --draft-reference to reproduce the old baseline.
