<div align="center">

<img src="app-icon.svg" width="88" alt="" />

<h1>on-screen-translator</h1>

**Windows için ücretsiz ekran çeviri uygulaması: kısayola basın, okuyamadığınız yazının çevresine bir kutu çizin, aynı yerde kendi dilinizde okuyun.**

Seçip kopyalayamadığınız yazılar için: oyunlar, PDF'ler, videolar, hata mesajları, kurulum pencereleri.

**[Windows için indir](https://github.com/erenisci/on-screen-translator/releases/latest)** · [English](README.md)

<img src="docs/assets/result.tr.png" width="820" alt="İngilizce bir oyunun görev ekranı: sarı kutudaki başlık ve yazı aynı yerde Türkçe duruyor" />

</div>

## Kurulum

1. [Son sürümün sayfasını](https://github.com/erenisci/on-screen-translator/releases/latest) açın, adı **`_x64-setup.exe`** ile biten dosyayı indirin. Yaklaşık 3 MB.
2. Dosyayı çalıştırın. Yönetici izni gerekmez.
3. Windows büyük olasılıkla **"Windows kişisel bilgisayarınızı korudu"** uyarısını gösterir. Önce **Ek bilgi**, sonra **Yine de çalıştır** seçeneğine basın.
4. Uygulama, hemen deneyebileceğiniz bir cümleyle açılır.

Windows 10 (1809 ve sonrası) ya da Windows 11 gerekir, 64 bit. Hesap da anahtar da istemez. O sayfadaki öteki dosyalar: `.msi` bilgisayardaki herkes için kurar ve yönetici ister, `portable.exe` kurulmadan çalışır.

**Bu uyarı neden çıkıyor?** Uygulamanın ücretli bir kod imzası yok, bu yüzden Windows onu kimin yaptığını bilmiyor. Bir yabancıya inanmak zorunda değilsiniz: kod herkese açık, kurulum dosyalarını GitHub [bu koddan](.github/workflows/release.yml) derliyor, sağlama toplamları da indirilen dosyanın yanında. Windows 11'de *Akıllı Uygulama Denetimi* (Smart App Control) açıksa uygulamayı tümüyle engelleyebilir ve [Windows tek bir uygulama için istisna tanımıyor](https://support.microsoft.com/topic/285ea03d-fa88-4d56-882e-6698afdb7003).

## Kullanım

1. **Alt+Shift+T** tuşlarına basın. Ekran donar.
2. Yazının çevresine bir kutu çizin.
3. Okuyun. Başka yazı için yeniden çizin.
4. **Esc** ile kaldığınız yere dönün.

<div align="center">
<img src="docs/assets/manual.tr.png" width="820" alt="İngilizce bir elektrikli süpürge kılavuzundan sayfa: yanıp sönen kırmızı ışığı anlatan paragraf aynı yerde Türkçe duruyor" />
</div>

Bilmekte fayda var: **Enter** aynı alanı yeniden okur; oyunda ya da filmde sıradaki satır için. **Ctrl+C** çeviriyi kopyalar, **+** ve **−** yazı boyutunu değiştirir. Uygulama iki çeviri arasında saatin yanında bekler. Kısayol yerine simgesine tıklayabilirsiniz; sağ tıklayınca Ayarlar ve Çıkış gelir.

## Neler yapar

- Çeviriyi **orijinal yazının üstüne**, yanındaki küçük bir panele ya da ikisine birden koyar.
- **Orijinal** panelde kalır: kopyalayabilir, başka bir dile çevirebilirsiniz.
- Yazının **dilini kendisi bulur**, çeviri için 51 dil sunar.
- **Birden çok ekranda** çalışır, ölçekleri farklı olsa da.
- **Ayağınıza dolaşmaz**: beklerken hiçbir şey çalıştırmaz. Ölçümümüzde o sırada 17,8 MB bellek kullandı, işlemciyi hiç kullanmadı.
- Arayüzü **Türkçe ve İngilizce**, açık ve koyu; yazı boyutu %200'e kadar çıkar.

| Panel | Ayarlar |
| - | - |
| <img src="docs/assets/panel.tr.png" width="380" alt="Panel: üstte İngilizce bir altyazının Türkçe çevirisi, altta orijinali, ikisinin de yanında kopyalama düğmesi" /> | <img src="docs/assets/settings.tr.png" width="420" alt="Ayarlar, Genel: dil, kısayol, çevirinin yeri, yazı boyutu, tema" /> |

## Kim çeviriyor

Uygulamanın kendisi ücretsiz. MyMemory ile hemen başlarsınız, servisi Ayarlar'dan değiştirebilirsiniz.

| Servis | Ücreti | Gereken |
| - | - | - |
| **MyMemory** (başta bu seçili) | Ücretsiz: günde yaklaşık 5.000 karakter, e-posta girerseniz 50.000 | Hiçbir şey |
| **DeepL** | [Ücretsiz ve ücretli planları var](https://www.deepl.com/pro-api) | Kendi anahtarınız |
| **Google Çeviri** | [Kullandıkça ödenir, her ay bir miktarı ücretsiz](https://cloud.google.com/translate/pricing) | Kendi anahtarınız |
| **LibreTranslate** | Kendi sunucunuzda ücretsiz | Sunucunun adresi |
| **Yapay zekâ modeli** | Kendi bilgisayarınızda ücretsiz, örneğin Ollama ile. Yoksa sağlayıcının fiyatı | Adres ve model, çoğu zaman anahtar. OpenAI uyumlu her sunucu olur |

## Gizlilik

1. Ekran görüntüsü bu bilgisayardan hiç çıkmaz.
2. Ekranınızdan yalnızca çizdiğiniz kutudaki yazı gönderilir, o da yalnızca Ayarlar'da seçili çeviri servisine.
3. Hesap yok, reklam yok, takip yok.

Yazıyı bilgisayarınızda Windows'un kendi metin tanıması (OCR) okur. Çevrilmek üzere internetten servise gider; bu yüzden parolaları kutuya almayın. Yapay zekâ modeli ya da LibreTranslate kendi bilgisayarınızda çalışıyorsa yazı da orada kalır. Anahtarlar Windows Kimlik Bilgileri Yöneticisi'nde saklanır, güncelleme yalnızca siz düğmeye basınca denetlenir. Her sözün nasıl tutulduğu (İngilizce): [docs/security.md](docs/security.md).

## Sorular

**Uygulama nerede?** Saatin yanında. Windows yeni simgeleri çoğu zaman gizler: oradaki **^** işaretine tıklayın.

**Kısayol çalışmıyor.** Önde yönetici olarak çalışan bir pencere varsa Windows kısayolu uygulamaya iletmez: saatin yanındaki simgeye tıklayın. Aynı tuşları başka bir uygulama kullanıyorsa Ayarlar'dan yenisini seçin.

**Oyunlarda çalışır mı?** Pencere modunda ve kenarlıksız modda çalışır. Gerçek tam ekran bir oyun ya da korumalı bir video görüntüsünü vermeyebilir, ya da simsiyah verebilir.

**Sürekli, canlı çeviri yapar mı?** Hayır. Siz isteyince, her seferinde bir kutuyu çevirir.

**Hangi dilleri okur?** Windows'unuzun okuyabildiklerini. Başkası için: Ayarlar, Çeviri, *Dil ekle*; dille birlikte *Optik karakter tanıma* özelliğini de kurun.

**Yanlış okuyor.** Çok küçük yazı (yaklaşık 8 piksel), süslü harfler, el yazısı ve dikey yazı zayıf noktaları.

**İnternetsiz çalışır mı?** Okur, ama çeviri için servis gerekir. Servise ulaşılamazsa orijinal yazı kalır ve kopyalanabilir.

**Virüs programım uyarı veriyor.** Her yerde çalışan bir kısayol ve ekran görüntüsü almak, tarayıcılara şüpheli görünür. Her sürümün sağlama toplamları yayında, kod da burada okunabilir.

**Nasıl güncellerim, nasıl kaldırırım?** Güncelleme: Ayarlar, Hakkında, *Güncellemeleri denetle*. Kaldırma: her uygulama gibi, Windows Ayarları'nda Uygulamalar bölümünden. `%APPDATA%\on-screen-translator` içindeki ayarlar ve günlükler, silinmeleri için kutuyu işaretlemezseniz kalır. Anahtarlar siz silene kadar Kimlik Bilgileri Yöneticisi'nde durur. Bir şey bozulduysa aynı kurulum dosyasını yeniden açıp *Onar* seçeneğini seçin.

**Başka bir sorun mu var?** [Bildirin](https://github.com/erenisci/on-screen-translator/issues/new/choose), Türkçe de yazabilirsiniz. Güvenlik açıklarını herkese açık yazmak yerine [gizli bildirin](SECURITY.md).

## Kendiniz derleyin

Node.js 20.19 ya da yenisi, Rust (MSVC) ve Visual Studio Build Tools ("Desktop development with C++") gerekir:

```bash
git clone https://github.com/erenisci/on-screen-translator
cd on-screen-translator
npm ci
npm run tauri dev
```

Ayarlar açılır, simgesi saatin yanında bekler. Çekirdek Rust ve Tauri 2, pencereler React. Belgeler İngilizce: [CONTRIBUTING.md](CONTRIBUTING.md), [yapısı](docs/architecture.md), [bilinen sınırlar](docs/limits.md), [tüm belgeler](docs/index.md). Nelerin değiştiği: [CHANGELOG.md](CHANGELOG.md).

## Lisans

[MIT](LICENSE), Eren İşci. Başkalarına ait parçalar: [simgeler](THIRD-PARTY-NOTICES.md), [kütüphaneler](THIRD-PARTY-LICENSES.txt).
