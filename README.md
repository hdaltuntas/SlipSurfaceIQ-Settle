# SlipSurfaceIQ Settle

Bağımsız, tek çalıştırılabilir ikili (**Rust / `egui`**) geoteknik oturma analizi masaüstü uygulaması (Nordic Dark · TR / EN).

Standalone single-binary native **Rust / `egui`** geotechnical settlement analysis desktop application (Nordic Dark · TR / EN).

---

## Özellikler / Features

- **Temel & Dolgu Geometrileri / Geometries**: Dikdörtgen (*rectangle*), Şerit (*strip*), Daire (*circle*) temeller ve şevli trapez dolgular (*embankment*).
- **Gerilme Dağılımı / Stress Distribution**: Boussinesq (elastik, Newmark / Flamant) ve 2:1 yayılma.
- **Ani Oturma / Immediate Settlement**: Tabakalı elastik (Steinbrenner $F_1, F_2$) ve Schmertmann et al. (1978) ($C_1, C_2, I_{zp}$).
- **Birincil Konsolidasyon & İkincil Sıkışma**: $C_c, C_r, e_0, \text{OCR}$ ile alt tabaka bazlı birincil oturma; Mesri $C_\alpha$ yaklaşımıyla ikincil sıkışma; Terzaghi 1B zaman–oturma eğrisi ($t_{50}, t_{90}$).
- **Akıllı Zemin Profili Editörü / Smart Soil Profile Editor**: Granüler / kohezyonlu türe göre konsolidasyon hücrelerinin otomatik etkinleştirilmesi, canlı toplam derinlik, tabaka sıralama (`↑` / `↓`) ve hızlı önayarlar (`+ Granüler`, `+ Kohezyonlu`).
- **Etkileşimli `egui_plot` Grafikleri / Interactive Plots**: 7 analiz grafiği (*Kesit & Boussinesq gerilme soğanı eş gerilme eğrileri*, *Derinlikle gerilmeler*, *Etki katsayıları*, *Derinlikle oturma*, *Zaman–oturma (log)*, *Noktalarda yığılı çubuk*, *Kesit oturma çanağı*) ve 4 parametrik çalışma grafiği (*OAT tarama*, *Histogram*, *Saçılım*, *Spearman $\rho$ Tornado*).
- **Parametrik & Güvenilirlik Çalışması / Parametric & Reliability Study**: Tek tek tarama (OAT), Latin hiperküp (LHS) ve Monte Carlo (MC) örneklemesi; iptal edilebilir arka plan işçisi ve ilerleme çubuğu; aşılma olasılığı $P_f$ (%95 Wilson güven aralığı ve $\beta$ güvenilirlik indeksi), Spearman $\rho$ duyarlılık ve RFC-4180 CSV dışa aktarma.
- **Tek Dosyalı Hesap Raporları & Proje Dosyaları**: Tüm vektör `<svg>` grafikleri ve `@media print` biçimlendirmesi gömülü tek dosyalı **HTML** hesap raporu, düz metin **TXT** özeti ve `.settle` / `.json` proje dosyası uyumluluğu.
- **Arayüz**: Sadece **Nordic Dark** tema ve canlı **Türkçe (`TR`) / English (`EN`)** dil geçişi.

---

## Ekran Görüntüleri / Screenshots

| Özet ve KPI Kartları (TR) | Zemin Editörü ve Gerilme Soğanı (TR) |
| --- | --- |
| ![Overview TR](docs/screenshots/settle-overview-tr.png) | ![Schematic Stress Bulb TR](docs/screenshots/settle-charts-stress-bulb-tr.png) |

| Zaman–Oturma Grafiği (EN) | Parametrik / Güvenilirlik Çalışması (TR) |
| --- | --- |
| ![Time-Settlement EN](docs/screenshots/settle-charts-time-en.png) | ![Parametric Study LHS TR](docs/screenshots/settle-study-lhs-tr.png) |

---

## Derleme ve Çalıştırma / Build & Run

Gereksinimler / Requirements: Rust toolchain (`1.85+` / stable; Ubuntu Linux üzerinde X11/OpenGL geliştirme başlıkları: `libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libgl1-mesa-dev`).

```bash
# Masaüstü uygulamasını derleyip başlat / Build & launch GUI (default TR)
cargo run --release

# İngilizce arayüzle veya mevcut bir .settle dosyasıyla aç / Launch in EN or open a project
cargo run --release -- gui --lang en --project demo.settle

# Örnek proje oluştur / Create an example .settle project
cargo run --release -- example demo.settle

# Komut satırından hesap ve HTML/TXT rapor üret / Headless run + reports
cargo run --release -- run demo.settle --lang tr --html rapor.html --txt ozet.txt

# Komut satırından parametrik/güvenilirlik çalışması ve CSV+HTML dışa aktarımı
cargo run --release -- study demo.settle --lang tr --csv calisma.csv --html rapor.html
```

---

## Doğrulama ve Testler / Verification & Tests

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

> **Not:** Otomatik sayısal parite ve kullanıcı arayüzü testleri bağımsız mühendislik doğrulamasının yerini tutmaz.

---

## Lisans / License

Copyright © 2026 **Hasan Deniz Altuntaş**.

Bu uygulamanın özgün kaynak kodu **GNU Affero General Public License, Version 3 only (`AGPL-3.0-only`)** ile lisanslanmıştır. Ayrıntılar için [LICENSE](LICENSE), [NOTICE](NOTICE) ve [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) dosyalarına bakın.
