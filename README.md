# SlipSurfaceIQ Settle

Bağımsız, yerel **Python / PySide6** geoteknik oturma analizi masaüstü uygulaması (Nordic Dark · TR / EN).

Standalone native **Python / PySide6** geotechnical settlement analysis desktop application.

---

## Özellikler / Features

- **Temel & Dolgu Geometrileri / Geometries**: Dikdörtgen, Şerit, Daire temeller ve şevli trapez dolgular (*embankment*).
- **Gerilme Dağılımı / Stress Distribution**: Boussinesq (elastik, Newmark / Flamant) ve 2:1 yayılma.
- **Ani Oturma / Immediate Settlement**: Tabakalı elastik (Steinbrenner $F_1, F_2$) ve Schmertmann et al. (1978) ($C_1, C_2, I_{zp}$).
- **Birincil Konsolidasyon & İkincil Sıkışma**: $C_c, C_r, e_0, \text{OCR}$ ile alt tabaka bazlı birincil oturma; Mesri $C_\alpha / C_c$ yaklaşımıyla ikincil sıkışma; Terzaghi 1B zaman–oturma eğrisi ($t_{50}, t_{90}$).
- **Akıllı Zemin Profili Editörü / Smart Soil Profile Editor**: Granüler / kohezyonlu tabakaya göre ilgili hücrelerin otomatik etkinleştirilmesi, canlı derinlik aralıkları, tabaka sıralama (`↑` / `↓`), çoğaltma ve hızlı ekleme.
- **Gömülü İnteraktif Grafikler / Embedded Interactive Plots**: PySide6 içine doğrudan gömülü Matplotlib (`FigureCanvasQTAgg`) ile yakınlaştırma, kaydırma, sıfırlama, canlı koordinat okuma ve yüksek çözünürlüklü PNG kaydı (7 analiz grafiği + 4 çalışma grafiği).
- **Parametrik & Güvenilirlik Çalışması / Parametric & Reliability Study**: Tek tek tarama (OAT), Latin hiperküp (LHS) ve Monte Carlo örneklemesi; arka planda çalışan ilerleme çubuğu ve iptal desteği; aşılma olasılığı (%95 güven aralığı ve $\beta$ güvenilirlik indeksi), Spearman $\rho$ tornado duyarlılık grafiği; CSV ve XLSX dışa aktarma.
- **Hesap Raporları & Proje Dosyaları**: Tek tıkla **PDF**, **HTML** ve **DOCX** hesap raporu dışa aktarma; `.settle` / `.json` proje dosyası kaydetme ve açma (SlipSurfaceIQ Suite `.settle` formatıyla tam uyumlu).
- **Arayüz**: Sadece **Nordic Dark** tasarım dili ve canlı **Türkçe / English** dil geçişi.

---

## Ekran Görüntüleri / Screenshots

| Özet ve KPI Kartları | Zemin Editörü ve Gerilme Soğanı |
| --- | --- |
| ![Summary](docs/screenshots/settle-summary-dark.png) | ![Soil & Schematic](docs/screenshots/settle-soil-schematic-dark.png) |

| Zaman–Oturma Grafiği | Parametrik / Güvenilirlik Çalışması |
| --- | --- |
| ![Time-Settlement](docs/screenshots/settle-time-chart-dark.png) | ![Parametric Study](docs/screenshots/settle-study-dark.png) |

---

## Kurulum ve Çalıştırma / Install & Run

Gereksinimler / Requirements: Python 3.10+.

```bash
python -m pip install -r requirements.txt
python main.py
```

Diğer başlatma seçenekleri / Additional launch options:

```bash
# İngilizce arayüzle aç / Launch in English
python main.py --lang en

# Mevcut bir .settle projesini doğrudan aç / Open a .settle project directly
python main.py gui project.settle

# Paket olarak çalıştır / Run as module
python -m settle_app

# Komut satırından örnek proje oluştur, analiz et ve PDF rapor al / Headless CLI
python main.py example -o demo.settle
python main.py --lang tr run demo.settle -o rapor.pdf
python main.py --lang tr study demo.settle -o calisma.xlsx
```

---

## Testler / Tests

```bash
python -m pip install -r requirements-dev.txt
python -m pytest
ruff check main.py settle_app tests scripts
```

> **Not:** Sayısal duman ve regresyon testleri bağımsız mühendislik doğrulamasının yerini tutmaz.

---

## Lisans / License

Copyright © 2026 **Hasan Deniz Altuntaş**.

Bu uygulamanın özgün kaynak kodu **GNU Affero General Public License, Version 3 only (`AGPL-3.0-only`)** ile lisanslanmıştır. Ayrıntılar için [LICENSE](LICENSE), [NOTICE](NOTICE) ve [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) dosyalarına bakın.
