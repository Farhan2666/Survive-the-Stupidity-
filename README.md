# Survive-the-Stupidity-

**Survive the Stupidity (STS)** — game survival roguelite pixel art, Epic + Meme. Semua nama karakter dalam game adalah plesetan; kemampuan dan cerita bersifat parodi fiksi.

## Asset repository — Batch 01–06

Aset asli tersimpan tanpa kompresi ulang di `assets/archives/`. Batch 03 disimpan sebagai tiga bagian biner karena batas transfer konektor. Skrip impor menggabungkan bagian tersebut dan memverifikasi SHA-256 semua arsip sebelum ekstraksi. Jumlah entri arsip: 213 file (termasuk metadata, preview dan salinan aset; bukan 213 aset unik).

### Ekstraksi
Dari root repository, jalankan Python 3:

```sh
python tools/import_assets.py
```

Hasil: `assets/extracted/batch_01/` sampai `batch_06/`. Setiap batch dipisahkan supaya aset lama tetap utuh. Skrip menolak menimpa file yang berbeda. Folder hasil ekstraksi diabaikan Git karena arsip asli telah disimpan di repo.

### Status produksi (draft)

| Karakter | Arah jalan | Frame per arah |
| --- | ---: | ---: |
| Pak Gemoy | 8/8 | 14 |
| Pak Lurus | 8/8 | 15 |
| Mas Pisang | 1/8 | 16 |
| Bang Migas | 1/8 | 16 |
| Si Traktor | 1/8 | 16 |

Target: 8 arah, 16–24 frame berjalan/berlari, 128×128 frame karakter, nama plesetan, animasi jurus, monster dan boss, kendaraan, tileset, Android/Windows/Web, serta gameplay 60 FPS. Target belum tercapai atau diuji di engine. Beberapa aset adalah sprite statis dan draft. Repo ini belum berisi game yang dapat dimainkan.

`assets/manifest.json` mencatat ukuran dan SHA-256 arsip sumber.
