# Panduan Pengguna whatSnap

[whatSnap](https://github.com/aryanchoudharypro/whatSnap) adalah klien WhatsApp native berbasis keyboard untuk Windows yang dibuat khusus bagi pengguna pembaca layar. Aplikasi ini tertaut ke akun WhatsApp di ponsel Anda, sama seperti WhatsApp Web dan WhatsApp untuk Windows, tanpa menggunakan browser.

whatSnap masih dalam tahap pengembangan. Fitur-fiturnya diuji menggunakan akun WhatsApp asli.

## Penafian
whatSnap adalah klien tidak resmi. Aplikasi ini tidak dibuat, didukung, atau disetujui oleh WhatsApp maupun Meta, serta tidak berafiliasi dengan keduanya.

Penggunaan klien pihak ketiga dapat melanggar Ketentuan Layanan WhatsApp. WhatsApp berhak membatasi, menangguhkan, atau memblokir akun yang menggunakannya kapan saja tanpa peringatan. Pengembang whatSnap tidak dapat membatalkan hal tersebut.

Anda menggunakan whatSnap atas risiko Anda sendiri. Jika Anda tidak siap kehilangan akun WhatsApp Anda, jangan gunakan whatSnap dengan akun tersebut. whatSnap disediakan apa adanya tanpa garansi. Penulis dan kontributornya tidak bertanggung jawab atas segala hal yang terjadi pada akun, data, atau perangkat Anda akibat penggunaannya, termasuk pembatasan, pemblokiran, dan kehilangan pesan.

## Persyaratan Sistem
- Windows 10 atau 11, pada arsitektur x64 atau arm64.
- WhatsApp di ponsel Anda. whatSnap adalah perangkat tertaut, sehingga Anda memerlukan ponsel dengan WhatsApp untuk menautkannya pertama kali.

## Fitur Utama
- Antarmuka pengguna native dengan kontrol yang bekerja optimal bersama pembaca layar. whatSnap mengumumkan perubahan saat terjadi, seperti pesan baru, status mengetik, dan status koneksi. Daftar pesan adalah kontrol daftar khusus yang menggunakan [AccessKit](https://accesskit.dev). Pembaca layar Anda membaca teks lengkap setiap pesan.
- Chat, grup, komunitas, saluran, pembaruan status, pesan berbintang, chat diarsipkan, dan riwayat panggilan.
- Pesan, lengkap dengan:
  - Balas, teruskan, edit, hapus, reaksi, dan bintang.
  - Foto, video, file audio, dokumen, kontak (buka kontak yang dikirim seseorang untuk mengirim pesan atau menyimpannya), stiker, dan kirim media sekali lihat. Seperti WhatsApp Web, pesan sekali lihat yang Anda terima hanya dapat dibuka di ponsel.
  - Pesan suara yang dapat dijeda saat merekam. whatSnap dapat menghilangkan kebisingan latar belakang dari rekaman.
  - Polling, kuis, dan acara. Polling dapat berakhir pada waktu tertentu, menyembunyikan nama pemilih, dan pertanyaannya dapat diedit apabila WhatsApp mengaktifkannya di akun Anda.
  - Stiker bersuara, lagu yang dibagikan, dan pesan terbaru yang dibagikan anggota saat menambahkan Anda ke grup.
  - Sebutan (mention), pratinjau tautan, dan pesan sementara.
  - Balasan dari Meta AI. whatSnap menampilkannya sebagai teks biasa tanpa simbol markdown, dan mengumumkan balasan setelah Meta AI selesai menulisnya.
- Panggilan suara dan video, baik di chat pribadi maupun grup:
  - Jawab atau tolak panggilan dari program apa pun menggunakan pintasan global.
  - Berbagi layar. Anda juga dapat tetap menyalakan kamera saat berbagi layar.
  - Peredam gema dan peredam kebisingan. Suara dari speaker atau bocoran dari headphone, seperti suara lawan bicara atau pembaca layar Anda, dihilangkan dari suara mikrofon bersama kebisingan latar belakang.
  - Angkat tangan, kirim reaksi, tambah peserta, serta bisukan atau keluarkan peserta dalam panggilan grup.
  - Tautan panggilan. Buat tautan atau bergabung ke panggilan lewat tautan.
  - Bergabung ke panggilan grup yang sedang berlangsung.
  - whatSnap menyambung ulang secara otomatis jika jaringan Anda terputus saat panggilan berlangsung.
- Beberapa akun WhatsApp dalam satu jendela. Setiap akun tetap terhubung dan memberi notifikasi, serta Anda dapat berpindah akun dengan `Ctrl+Shift+A`.
- Penampil status dan pemutar video bawaan di dalam aplikasi.
- Emoji dan stiker, termasuk toko stiker WhatsApp dan stiker favorit Anda.
- Pemeriksaan ejaan di kotak pesan menggunakan pemeriksa ejaan Windows.
- Daftar chat dan filter, kunci chat, bisukan, sematkan, arsipkan, ekspor, dan laporkan.
- Pengaturan yang tersinkronisasi dengan WhatsApp Web dan WhatsApp untuk Windows.
- Pintasan keyboard yang dapat disesuaikan.
- Ikon baki sistem (tray), notifikasi Windows, dan suara untuk setiap jenis peristiwa.
- Tautan `whatsapp://` dan halaman `wa.me` terbuka langsung di whatSnap.
- Kirim file ke whatSnap dari File Explorer atau dari menu Bagikan (Share) Windows.

## Pemasangan
Unduh Development Build whatSnap dari [halaman rilis](https://github.com/aryanchoudharypro/whatSnap/releases). Versi ini memuat setiap perubahan segera setelah dibuat.

Rilis menyediakan file berikut:

- `whatSnap_setup.exe` memasang whatSnap. Pemasang dapat menambahkan ikon desktop serta menambahkan whatSnap ke menu Bagikan Windows.
- `whatSnap.zip` adalah versi portabel. Ekstrak ke sebuah folder, lalu jalankan `whatSnap.exe`. Pastikan folder `backend` tetap berada di sebelah `whatSnap.exe`.
- `whatSnap_setup-arm64.exe` dan `whatSnap-arm64.zip` adalah versi yang sama untuk komputer Windows berbasis ARM.

## Pembaruan
whatSnap memeriksa versi baru saat dibuka. Jika tersedia, aplikasi menampilkan daftar perubahan dan menanyakan apakah Anda ingin memperbarui. Jika Anda memilih ya, whatSnap mengunduh pembaruan, menutup aplikasi, memasangnya, lalu membukanya kembali. Anda tidak perlu menautkan ponsel lagi.

Untuk memeriksa secara manual, gunakan `Bantuan -> Periksa Pembaruan...`. Untuk mematikan pemeriksaan otomatis saat mulai, atur di tab Umum pada Pengaturan. Sejak versi 0.2.0, whatSnap selalu memperbarui ke Development Build terbaru; tidak ada kanal stabil terpisah.

whatSnap hanya memasang pembaruan yang tanda tangan digitalnya valid. Salinan portabel memperbarui file di foldernya sendiri, sedangkan salinan terpasang menjalankan pemasang baru.

## Flag Server
WhatsApp mengaktifkan fitur baru secara bertahap per akun menggunakan flag fitur yang dikirim server ke setiap perangkat tertaut. Untuk melihatnya, gunakan `Bantuan -> Ekspor Flag Server...` lalu pilih lokasi penyimpanan file teks. File tersebut mencantumkan flag yang berbeda dari bawaan WhatsApp Web di bagian atas agar fitur akses awal pada akun Anda langsung terlihat, diikuti flag yang belum dikenal WhatsApp Web, lalu flag yang sama dengan bawaannya.

whatSnap mengikuti flag ini seperti WhatsApp Web. Saat WhatsApp mengaktifkannya di akun Anda, Anda akan mendapatkan:

- Hingga 4 pesan tersemat per chat (sebelumnya 3), serta opsi `Tidak pernah kedaluwarsa` saat menyematkan.
- `@all` di grup untuk menyebut semua anggota. Ketik `@` lalu pilih `Semua orang (@all)`. Di grup besar hanya admin yang dapat menggunakannya. Di grup yang dibisukan, opsi `Bisukan sebutan @all` di menu konteks daftar chat menghentikan notifikasi dari `@all`.
- Tag anggota di samping nama pengirim di grup, misalnya `Ana (Panitia)`.
- Waktu berakhir polling dan opsi sembunyikan nama pemilih. Lihat bagian Polling di bawah.
- Stiker bersuara. Stiker bersuara dibacakan sebagai `Stiker bersuara`, dan `Putar suara` pada menu aksinya memutar suaranya tiga kali seperti WhatsApp.
- Menjadwalkan foto dan video. Lihat bagian Pesan Terjadwal di bawah.
- Pembaruan status dari saluran yang Anda ikuti di bagian Status.
- Tema chat. Tema chat dari WhatsApp memberi warna pada gelembung pesan Anda dan latar belakang chat. Pembaca layar tetap membaca chat seperti biasa.

## Menautkan Ponsel Anda
Saat pertama kali membuka whatSnap, aplikasi meminta Anda menautkan ponsel. Ada dua cara:

- Dengan nomor telepon. Pilih negara Anda (awalnya mengikuti pengaturan negara Windows), ketik nomor telepon Anda, lalu tekan `Lanjutkan`. whatSnap menampilkan kode pemasangan. Di ponsel Anda, buka WhatsApp, masuk ke `Perangkat tertaut`, pilih `Tautkan perangkat`, lalu pilih `Tautkan dengan nomor telepon saja` dan ketik kodenya.
- Dengan kode QR. Tekan `Hubungkan dengan Kode QR`. Di ponsel Anda, buka WhatsApp, masuk ke `Perangkat tertaut`, pilih `Tautkan perangkat`, lalu pindai kodenya. Kode QR diperbarui otomatis secara berkala. Setelah beberapa menit pembaruan berhenti, dan tombol `Muat Ulang Kode QR` dapat mengambil kode baru. `Escape` kembali ke mode nomor telepon.

Setelah tertaut, whatSnap mengambil chat terbaru dari ponsel Anda. Proses ini dapat memakan waktu beberapa menit.

Selama sinkronisasi, bilah status menampilkan `Menyinkronkan pesan lama` beserta persentasenya, seperti `45% selesai`, sama seperti WhatsApp Web. Biarkan WhatsApp tetap terbuka di ponsel hingga selesai. Jika ponsel berhenti mengirim selama dua menit, bilah status menampilkan `Sinkronisasi dijeda. Buka WhatsApp di ponsel Anda untuk melanjutkan sinkronisasi.` Saat whatSnap dibuka kembali setelah lama ditutup, bilah status menampilkan `Mengunduh pesan` beserta kemajuan pesan yang tertinggal.

Untuk memutuskan tautan komputer ini, gunakan `Akun -> Keluar`. Keluar tidak memiliki pintasan agar Anda tidak keluar secara tidak sengaja.

## Beberapa Akun
Anda dapat menautkan lebih dari satu akun WhatsApp, misalnya nomor pribadi dan kantor. Gunakan `Akun -> Akun...` (`Ctrl+Shift+A`). Daftar `Akun tertaut` menampilkan nama dan nomor setiap akun, akun mana yang sedang tampil di layar, serta jumlah chat belum dibaca di akun lainnya.

- Untuk menampilkan akun lain, pilih akun lalu tekan `Enter` atau tombol `Beralih`. Tombol `Beralih` hanya muncul ketika akun yang dipilih bukan akun yang sedang tampil. Jendela akan dikosongkan lalu diisi dengan chat akun tersebut. Draf yang belum terkirim tetap tersimpan di masing-masing akun.
- Untuk menambah akun, tekan `Tambah Akun...`. whatSnap membuka jendela masuk dan Anda menautkan ponsel baru seperti pertama kali. Jika jendela masuk ditutup, whatSnap kembali ke akun sebelumnya.
- Untuk memberi nama khusus pada akun, seperti Kerja, tekan `Ubah Nama...`. Kosongkan nama untuk memakai nama WhatsApp asli akun tersebut.
- Untuk mengatur cara akun lain memberi tahu Anda saat tidak sedang tampil, tekan `Notifikasi...`. Untuk pesan, pilih notifikasi dan suara, notifikasi saja, suara saja, atau mati. Untuk panggilan, pilih beralih ke akun dan berdering, notifikasi saja, atau mati. Pengaturan notifikasi per chat tetap berlaku, sedangkan akun yang sedang tampil selalu memakai pengaturan normal.
- Untuk menghapus akun, tekan `Hapus...`. whatSnap mengeluarkannya dari WhatsApp (sehingga hilang dari perangkat tertaut di ponsel) dan menghapus pesan serta medianya dari komputer ini. Chat di ponsel Anda tetap aman. Anda tidak dapat menghapus satu-satunya akun; gunakan `Akun -> Keluar` untuk itu.

Setiap akun tetap terhubung selama whatSnap berjalan, bukan hanya akun yang sedang tampil. Pesan ke akun lain tetap memutar suaranya dan menampilkan notifikasi dengan nama akun dalam tanda kurung siku setelah nama chat. Memilih notifikasi akan beralih ke akun tersebut dan membuka chatnya. Opsi `Tandai sudah dibaca` pada notifikasi menandai chat sebagai terbaca tanpa berpindah akun. Saat akun lain menerima panggilan, whatSnap beralih ke akun tersebut dan berdering agar Anda bisa langsung menjawab. Saat sedang menelepon atau merekam pesan suara, whatSnap tidak berpindah akun: notifikasi akan menyebut siapa yang menelepon dan ke akun mana.

Jika ada lebih dari satu akun, judul jendela diawali nama akun yang sedang aktif. Saat akun lain memiliki chat belum dibaca, judul jendela dan ikon baki juga menyebut jumlahnya, misalnya `2 chat belum dibaca di akun lain`. Chat yang dibisukan, diarsipkan, atau akun dengan notifikasi pesan mati tidak dihitung.

## Tata Letak Jendela Utama
Jendela utama terdiri dari tiga bagian:

- Daftar Navigasi Utama menampilkan bagian-bagian whatSnap: Chat, Panggilan, Status, Pesan Berbintang, Chat Diarsipkan, Komunitas, dan Saluran.
- Daftar dari bagian yang aktif, misalnya daftar chat Anda. Di atasnya terdapat kolom pencarian (`Cari atau mulai chat baru` di Chat), kotak `Filter`, dan tombol `Chat Baru`.
- Panel chat yang terbuka, berisi daftar Pesan dan kotak ketik pesan.

Gunakan `Tab` dan `Shift+Tab` untuk berpindah antar kontrol. Gunakan `Alt+1` sampai `Alt+7` untuk melompat ke bagian mana saja. Pintasan ini juga tercantum di menu Buka (Go).

Untuk mengubah urutan bagian, pilih satu bagian di daftar Navigasi Utama lalu tekan `Ctrl+Shift+Panah Kiri` atau `Ctrl+Shift+Panah Kanan`. Menu Buka mengikuti urutan yang sama, sementara pintasan `Alt` tetap melekat pada masing-masing bagian.

## Bagian

| Bagian | Pintasan | Isi yang ditampilkan |
|---|---|---|
| Chat | `Alt+1` | Chat pribadi dan grup Anda. |
| Panggilan | `Alt+2` | Riwayat panggilan terbaru. Bagian `Sedang berlangsung` di atas menampilkan panggilan yang sedang Anda ikuti (tekan `Enter` untuk mengembalikan jendela panggilan) serta panggilan grup yang masih dapat Anda ikuti. |
| Status | `Alt+3` | Pembaruan status kontak Anda dan status Anda sendiri. |
| Pesan Berbintang | `Alt+4` | Pesan yang Anda beri bintang di semua chat. |
| Chat Diarsipkan | `Alt+5` | Chat yang Anda arsipkan. |
| Komunitas | `Alt+6` | Komunitas dan grup di dalamnya. |
| Saluran | `Alt+7` | Saluran yang Anda ikuti. |

Chat yang diarsipkan akan keluar dari arsip ketika pesan baru masuk, kecuali jika `Tetap arsipkan chat` aktif di pengaturan WhatsApp ponsel Anda. whatSnap mengikuti pengaturan ponsel Anda seperti WhatsApp Web.

## Chat

### Daftar Chat
Setiap chat menampilkan nama, jumlah pesan belum dibaca, dan pesan terakhir. Grup juga menyebutkan berapa pesan belum dibaca yang menyebut Anda, menyebut semua orang, atau membalas pesan Anda, misalnya "3 pesan belum dibaca, 1 sebutan". Saat Anda meninggalkan chat dengan teks yang belum dikirim, chat menampilkan "Draf:" diikuti teks tersebut menggantikan pesan terakhir seperti di WhatsApp Web, hingga Anda mengirimnya, menghapusnya, atau pesan baru masuk. Tekan `Enter` untuk membuka chat. Tekan tombol Applications atau `Shift+F10` untuk membuka menu aksi chat. Menu ini memuat opsi berikut sesuai jenis chatnya:

- `Info kontak`, atau `Info saluran` untuk saluran. `Info saluran` menampilkan detail saluran tanpa membukanya, sehingga tidak ditandai sebagai sudah dibaca.
- `Sematkan chat` atau `Lepas sematan chat`. Chat diarsipkan tidak memiliki `Sematkan chat`; menyematkan chat mengeluarkannya dari arsip, dan mengarsipkan chat melepas sematannya seperti di WhatsApp Web.
- `Arsipkan chat` atau `Batal arsipkan chat`
- `Kunci chat` atau `Buka kunci chat`
- `Tandai sudah dibaca` atau `Tandai belum dibaca`
- `Tambah ke favorit` atau `Hapus dari favorit`
- `Tambah ke daftar...`
- `Ekspor chat...` dan `Ekspor teks saja (Markdown)...`
- `Keluar dari grup...`
- `Bersihkan chat...`
- `Laporkan...`
- `Blokir kontak...` atau `Buka blokir kontak`
- `Hapus chat...`
- `Bisukan notifikasi` atau `Bunyikan notifikasi`
- `Pengaturan notifikasi...`

### Pencarian dan Filter
Ketik di kolom `Cari atau mulai chat baru` untuk menemukan chat, kontak, dan pesan. Tekan `Ctrl+/` untuk berpindah ke kolom ini dari mana saja. Seperti di WhatsApp Web:

- Chat dicari berdasarkan nama kontak atau nama grup, nama profil WhatsApp atau nama bisnis, nomor telepon, atau "Saya" untuk chat dengan diri sendiri. Huruf besar/kecil dan aksen tidak berpengaruh, dan jika mengetik lebih dari satu kata, setiap kata harus ada di nama yang sama dalam urutan bebas. Isi pesan, pesan terakhir, dan draf tidak digunakan untuk mencocokkan nama chat.
- Dengan filter `Semua chat`, hasil pencarian dibagi hingga tiga bagian dengan judul masing-masing: `Chat` (termasuk chat diarsipkan), lalu `Kontak` yang belum punya chat, lalu `Pesan` yang berisi kata kunci dari terbaru. Pencarian pesan berjalan setelah Anda berhenti mengetik minimal dua huruf atau satu emoji. Saat mencapai pesan terakhir yang ditemukan, whatSnap memuat hasil berikutnya. Tekan `Enter` pada sebuah pesan untuk membuka chat tepat di pesan itu.
- Dengan filter lain, pencarian hanya mencari di dalam chat pada filter tersebut, dan label kolom menyesuaikan, misalnya `Cari chat belum dibaca`.
- Di kolom pencarian, `Enter` membuka hasil pertama, dan `Panah Bawah` di akhir teks menuju hasil pertama. `Panah Atas` di hasil pertama kembali ke kolom pencarian. `Escape` membersihkan pencarian, mempertahankan filter, lalu memindahkan fokus ke daftar chat. Setelah menutup chat yang dibuka dari hasil pencarian, `Escape` di daftar chat membersihkan pencarian dan menampilkan daftar penuh.

Jika Anda mengetik nomor telepon yang belum ada di chat atau kontak, whatSnap menanyakannya ke WhatsApp setelah Anda berhenti mengetik seperti WA Web. Jika terdaftar di WhatsApp, nomor tampil di bawah `Tidak ada di kontak Anda` bersama nama WhatsApp jika diketahui. Tekan `Enter` untuk membuka chat. Jika tidak terdaftar, daftar akan menginformasikannya.

Jika tidak ada yang cocok, daftar menampilkan "Tidak ada chat, kontak, atau pesan yang ditemukan". Jika sebuah filter kosong, daftar menyatakannya, misalnya "Tidak ada chat belum dibaca".

Kotak `Filter` menyaring chat: Semua chat, Belum dibaca, Favorit, Grup, serta daftar chat buatan Anda sendiri. Untuk membuat, mengganti nama, atau menghapus daftar chat, gunakan `Chat -> Kelola Daftar...`. Daftar chat Anda tersinkronisasi dengan ponsel.

### Chat Baru dan Grup
- `Ctrl+N` memulai chat baru. Anda bisa memilih kontak atau mengetik nomor telepon. Jika WhatsApp mengaktifkan nama pengguna untuk akun Anda, Anda juga bisa mengetik `@username` atau `@username:kunci` bagi pengguna yang memakai kunci nama pengguna. Jika mereka memerlukan kunci yang belum Anda ketik, tekan `Enter` pada barisnya lalu masukkan kuncinya.
- `Ctrl+Shift+N` membuat grup baru.
- `Chat -> Komunitas Baru...` membuat komunitas baru.

### Chat Terkunci
Chat terkunci tidak muncul di daftar chat. Saat Anda memiliki chat terkunci, tombol `Chat Terkunci` muncul di bawah `Chat Baru`. Tekan tombol tersebut dan masukkan kode rahasia Anda untuk menampilkannya.

Saat chat terkunci ditampilkan, judul bagian menjadi `Chat Terkunci` dan kotak pencarian hanya mencari di dalamnya. `Escape` di dalam chat terkunci kembali ke daftar chat terkunci, dan `Escape` di daftar tersebut menguncinya kembali. Membuka kunci chat terkunci terakhir akan mengembalikan Anda ke daftar chat biasa. Chat terkunci tidak dihitung pada angka belum dibaca di ikon baki selama terkunci.

Jika Anda mengaktifkan `Sembunyikan chat terkunci` di WhatsApp ponsel, tombol `Chat Terkunci` ikut tersembunyi. Ketik kode rahasia Anda di kotak pencarian daftar chat: whatSnap mengumumkan `Chat terkunci tersedia.` dan tombolnya muncul. Tekan `Enter` di kotak pencarian atau tekan tombolnya untuk membukanya.

Agar tombol tetap tampil setiap saat, aktifkan `Selalu tampilkan tombol Chat Terkunci, meskipun chat terkunci disembunyikan di ponsel` pada Pengaturan, Kunci Chat. Secara bawaan opsi ini nonaktif seperti WhatsApp Web. Menekan tombol tetap meminta kode rahasia Anda.

Jika Anda meneruskan pesan atau mengirim file maupun teks ke kontak yang chatnya terkunci, whatSnap meminta kode rahasia terlebih dahulu lalu mengirimkannya setelah kode benar, seperti WhatsApp di ponsel.

Untuk mengunci atau membuka chat terkunci di komputer ini, ponsel Anda perlu memiliki kode rahasia. Atur di WhatsApp ponsel melalui `Pengaturan > Privasi > Kunci chat > Kode rahasia`.

Di Pengaturan, Kunci Chat, opsi `Kunci Ulang Chat Saat Diam Selama` mengunci kembali chat terkunci setelah durasi tertentu tanpa penekanan tombol. Bawaannya adalah `Tidak pernah`.

`Kunci ulang chat saat whatSnap diminimalkan atau disembunyikan` langsung menguncinya saat jendela diminimalkan atau disembunyikan ke baki. Bawaannya nonaktif.

`Beri notifikasi untuk pesan di chat terkunci saat masih terkunci` aktif secara bawaan, dan hanya menampilkan "1 pesan baru" tanpa nama pengirim atau isi pesan. Matikan jika tidak ingin suara atau notifikasi apa pun dari chat terkunci.

### Notifikasi Chat
`Pengaturan notifikasi...` pada menu aksi chat membuka dialog dengan pengaturan berikut:

- `Saat pesan masuk`: `Sesuai Pengaturan`, `Notifikasi dan suara`, `Notifikasi saja, tanpa suara`, `Suara saja, tanpa notifikasi`, atau `Mati di komputer ini`. Pengaturan ini hanya berlaku di komputer ini, bukan ponsel.
- `Nada notifikasi`: suara untuk chat ini. `Bawaan` memakai nada pesan atau grup dari Pengaturan. Anda juga dapat memilih `Peringatan 1` sampai `Peringatan 10`, `File suara khusus`, atau `Tidak ada`. Setiap nada diputar saat dipilih. Nada bawaan ikut tersinkronisasi dengan WhatsApp untuk Windows dan WhatsApp Web, sedangkan file suara khusus hanya di komputer ini.
- `Nada dering`: nada untuk panggilan dari chat ini. `Bawaan` memakai nada dering panggilan atau panggilan grup dari Pengaturan. Anda juga dapat memilih `WhatsApp`, nada dering Windows, `File suara khusus`, atau `Tidak ada`. Pengaturan ini hanya di komputer ini.
- Setelah memilih `File suara khusus`, tekan Tab ke tombol `Pilih File ...` untuk memilih file audio seperti MP3 atau WAV. Nama file akan tampil di tombol setelah dipilih.
- `Sembunyikan isi pesan`: notifikasi dari chat ini tidak menampilkan teks pesannya.

Untuk chat diarsipkan, `Peringatan arsip` mengatur cara chat memberi tahu pesan baru.

## Chat yang Terbuka
Chat yang terbuka memiliki kontrol berikut secara berurutan:

- Tombol bagian atas: `Data percakapan`, `Cari dalam percakapan`, `Panggil`, dan `Panggilan video`. Jika sedang ada panggilan grup berlangsung, tombol `Gabung panggilan` juga muncul.
- Daftar Pesan.
- Tombol untuk pesan yang dipilih, seperti `Putar pesan suara`, `Buka`, `Simpan sebagai`, dan `Unduh`.
- Tautan yang ada di pesan terpilih, hingga lima tautan berurutan. Tautan yang memiliki pratinjau membacakan judul dan deskripsi pratinjau terlebih dahulu lalu alamat tautannya, misalnya `Judul video. Deskripsi video. https://youtu.be/... tautan`. Tautan di dalam kutipan balasan tidak disertakan. Enter membuka tautan (tautan WhatsApp di whatSnap, tautan lain di browser). Enter pada pesan yang punya beberapa tautan tetap memungkinkan Anda memilih salah satu. Jika salah satu kontrol ini sedang fokus lalu hilang (misalnya pesan suara selesai atau pesan dihapus), fokus kembali ke Daftar Pesan.
- Tombol `Emoji dan stiker`.
- Kotak pesan, bernama `Ketik pesan ke` diikuti nama chat (`Ketik pesan ke grup` diikuti nama grup) agar Anda tahu kepada siapa Anda menulis.
- Tombol `Tambah lampiran`, `Kirim pesan`, dan `Rekam pesan suara`.

Tombol yang memiliki pintasan menyebutkan pintasannya setelah nama dan perannya, seperti item menu, misalnya `Tombol Rekam pesan suara Ctrl+Shift+R`, dan menampilkannya di tooltip. Judul jendela diawali nama chat yang terbuka.

Saat membuka chat, fokus berada di Daftar Pesan. Jika ingin langsung masuk ke kotak pesan seperti WA Web, aktifkan `Buka chat di kotak pesan, bukan di daftar pesan` pada tab Chat di Pengaturan. Chat yang dibuka dari hasil pencarian atau tautan tetap menuju pesan targetnya.

Tekan `Alt+Shift+A` untuk menelepon chat yang terbuka, atau `Alt+Shift+V` untuk panggilan video. Di grup yang sedang ada panggilan, keduanya akan bergabung ke panggilan tersebut. Tekan `Alt+M` untuk melompat ke Daftar Pesan. Tekan `Alt+E` untuk ke kotak pesan, dan tekan `Alt+E` lagi untuk kembali ke posisi sebelumnya. Tekan `Alt+T` untuk mendengar status chat seperti online atau sedang mengetik. Tekan `Alt+L` untuk menyalakan/mematikan pembacaan pesan baru secara otomatis di chat aktif. Tekan `Alt+I` untuk membuka info chat. Tekan `Escape` untuk menutup chat.

### Daftar Pesan
Pesan terbaru berada di bagian bawah. Saat bergerak ke atas, whatSnap memuat pesan yang lebih lama. Baris tanggal memisahkan setiap hari. Dengan mouse, saat membaca pesan lama, tanggal tampil di atas daftar dan tombol bulat di kanan bawah melompat ke pesan terbaru beserta jumlah pesan baru yang masuk. Dari keyboard, `End` melakukan hal yang sama.

| Tombol | Aksi |
|---|---|
| `Panah Atas` dan `Panah Bawah` | Berpindah satu pesan. |
| `Page Up` dan `Page Down` | Berpindah satu layar, atau sejumlah pesan sesuai pengaturan `Page Up dan Page Down di daftar chat dan daftar pesan berpindah sebesar` pada tab Chat di Pengaturan. |
| `Home` | Menuju pesan paling lama di chat. |
| `End` | Menuju pesan paling baru di chat. |
| `Enter` | Memutar pesan suara. Pada panggilan, menelepon balik atau bergabung. Pada kartu kontak, membukanya. Pada lokasi, membukanya di Google Maps. |
| `Spasi` | Memutar atau menjeda pesan suara. |
| `Shift+Spasi` | Menghentikan pesan suara yang sedang diputar atau dijeda. |
| `Shift+Enter` | Menampilkan teks lengkap pesan dalam dialog. |
| `Panah Kiri` | Pada pesan balasan, membacakan pesan yang dibalas. |
| `Panah Kiri` dua kali | Pada pesan balasan, melompat ke pesan yang dibalas. Jika balasan mengutip pesan dari chat lain (misalnya balasan pribadi dari grup), whatSnap membuka chat tersebut tepat di pesan yang dikutip seperti WhatsApp Web. |
| `Panah Kanan` | Pada pesan yang punya balasan, membacakan balasan berikutnya. |
| `Panah Kanan` dua kali | Melompat ke balasan berikutnya untuk pesan terpilih. Setelah melompat ke pesan kutipan dengan `Panah Kiri` dua kali, tombol ini membawa Anda kembali ke balasannya. |
| `T` | Membacakan status dan waktu pesan saja, misalnya "Dibaca, dikirim pukul 10:42". |
| `R` | Balas. |
| `E` | Edit pesan Anda. |
| `S` | Beri bintang atau hapus bintang. |
| `F` | Teruskan. |
| `V` | Pilih suara di polling, atau jawab acara. |
| `Delete` | Hapus. |
| `Alt+Shift+R` | Beri reaksi, atau lihat siapa yang bereaksi. |
| `Ctrl+1` sampai `Ctrl+0` | Beri reaksi cepat dengan salah satu dari 10 emoji reaksi cepat Anda. Tekan lagi untuk membatalkan reaksi. |
| `Ctrl+C` | Salin teks atau file pesan. |
| `Ctrl+V` | Kirim file, tangkapan layar, atau gambar yang disalin. |
| `Ctrl+Spasi` | Nyalakan atau matikan mode seleksi. |
| `Tombol Applications` atau `Shift+F10` | Buka menu aksi pesan. |

Dari mana saja di dalam chat yang terbuka, `Alt+Shift+1` membacakan pesan terbaru, `Alt+Shift+2` pesan sebelumnya, hingga `Alt+Shift+0` untuk pesan terbaru ke-10 tanpa memindahkan kursor di daftar pesan. Tekan tombol yang sama dua kali dengan cepat untuk membuka pesan itu di dialog `Lihat Teks Pesan`. Jika pesan terbaru belum dimuat karena Anda menggulir ke atas, tekan `End` di daftar pesan terlebih dahulu.

Jika `Mengetik huruf di daftar pesan memulai pesan` aktif di Pengaturan, mengetik huruf, angka, atau tanda baca di daftar pesan langsung memindahkan Anda ke kotak pesan bersama karakter tersebut. Tombol huruf di daftar pesan lalu membutuhkan `Alt`: `Alt+R` untuk membalas, `Alt+F` untuk meneruskan, `Alt+S` untuk memberi bintang, `Alt+V` untuk memilih di polling, dan `Alt+J` untuk mundur. `Alt+E`, `Alt+L`, dan `Alt+T` tetap berfungsi sebagai `Lompat ke Kotak Pesan`, `Bacakan Pesan Baru`, dan `Umumkan Status Chat`, sehingga untuk mengedit, maju di pesan suara, atau mendengar status pesan dari daftar, atur tombol lain di `Pintasan Keyboard...`.

Saat pesan suara diputar, `Panah Kiri` dan `J` mundur 5 detik, sedangkan `Panah Kanan` dan `L` maju 5 detik. Untuk mengubah langkahnya dari 2 detik hingga 1 menit, atur `Mundur dan maju di pesan suara sebesar` pada tab Chat di Pengaturan. Saat dijeda, tombol tersebut tidak memengaruhi posisi agar tetap dijeda. Untuk mengubah kecepatan, tekan `[` agar lebih lambat atau `]` agar lebih cepat, atau gunakan tombol kecepatan (berlabel kecepatan saat ini, misalnya `1.0x`). Seperti WA Web, kecepatan pilihan Anda dipertahankan untuk semua pesan suara.

Untuk menghentikan pesan suara, tekan `Shift+Spasi`. Pemutaran berikutnya akan dimulai dari awal. Menutup chat atau membuka chat lain juga menghentikan pesan suara.

Menu aksi pesan memuat opsi yang relevan dengan pesan tersebut: `Salin`, `Salin Tautan`, `Balas`, `Balas secara pribadi`, `Teruskan...`, `Edit`, `Hapus`, `Beri reaksi...` (atau `Beri reaksi / Reaksi...`, atau `Reaksi...` jika tidak bisa bereaksi), `Beri bintang` atau `Hapus bintang`, `Coba kirim lagi`, `Minta ulang`, `Simpan pesan suara...`, `Info Pesan`, `Salin semua foto`, `Salin Nomor`, `Kirim Pesan ke Nomor`, `Kirim Pesan ke Kontak`, `Lihat Kontak...`, `Unduh Kontak...`, `Buka di peta`, `Putar suara`, `Edit pertanyaan polling...`, dan `Laporkan...`. `Salin Tautan` menyalin tautan dalam pesan dan menanyakan pilihannya jika ada lebih dari satu. Saat bereaksi, whatSnap mengumumkan "Bereaksi dengan" dan emojinya, atau "Reaksi dihapus". Di grup, submenu pengirim memungkinkan Anda mengirim pesan atau meneleponnya. Di saluran, submenu memungkinkan Anda menyematkan kiriman atau melihat siapa yang bereaksi atau memilih.

### Reaksi
Pesan yang memiliki reaksi membacakan reaksinya setelah teks pesan. Di grup dengan 4 reaksi atau lebih, pesan membacakan jumlah orang per emoji, misalnya "reaksi: 👍 3 termasuk Anda, ❤️ 2". Jika kurang dari 4, pesan membacakan setiap orang, misalnya "Amir bereaksi dengan 👍". Keduanya dibatasi maksimal 5 reaksi lalu "dan 3 reaksi lainnya". Opsi `Cara reaksi dibacakan di chat` pada tab Chat di Pengaturan dapat diatur untuk selalu memakai ringkasan jumlah atau selalu menyebut nama.

Jika pesan terpilih memiliki reaksi, tombol `Lihat reaksi` muncul setelah daftar pesan dalam urutan Tab untuk membuka daftar pemberi reaksi.

`Alt+Shift+R`, atau `Beri reaksi...` di menu aksi, membuka dialog Reaksi. Jika belum ada reaksi, dialog menampilkan kolom `Cari emoji` dan daftar `Reaksi` berisi reaksi cepat Anda diikuti emoji yang baru digunakan. Di daftar, `Enter` mengirim reaksi emoji terpilih, angka `1` sampai `0` mengirim reaksi cepat Anda, dan `Delete` menghapus reaksi Anda. Memilih emoji yang sudah Anda berikan juga menghapusnya. Jika sudah ada yang bereaksi, dialog memiliki dua tab: `Beri reaksi` dan `Siapa yang bereaksi` (`Ctrl+Tab` untuk berpindah). Tab `Siapa yang bereaksi` menampilkan daftar orang beserta emoji dan waktunya, dengan `Filter menurut reaksi` untuk menyaring satu emoji saja. Pada baris Anda sendiri, `Delete` menghapus reaksi Anda.

`Ctrl+1` sampai `Ctrl+0` di daftar pesan langsung mengirim reaksi cepat tanpa membuka dialog. Untuk mengatur emojinya, buka `Sesuaikan Reaksi Cepat (Ctrl+1 hingga Ctrl+0)...` di tab Chat pada Pengaturan.

### Lokasi
Lokasi menampilkan nama tempat dan alamat jika tersedia. Tekan `Enter` atau pilih `Buka di peta` di menu aksi untuk membukanya di Google Maps seperti WhatsApp Web. Seperti WhatsApp Web, lokasi terkini (live location) hanya bisa dipantau di ponsel; whatSnap membuka titik lokasi awal berbagi.

### Kartu Kontak
Saat seseorang mengirim kontak, pesan dibacakan sebagai `Kontak:` diikuti namanya. Tekan `Enter` untuk membuka dialog `Lihat kontak`. Pesan berisi beberapa kontak membuka daftar semuanya lengkap dengan posisi, misalnya `(2 dari 3)`.

Kontak yang hanya berisi nama dan satu nomor tampil dalam satu baris. Jika lebih lengkap, daftar menampilkan nama dan jabatan, setiap nomor WhatsApp, alamat email, alamat rumah dan kantor, nomor telepon lain, tanggal lahir, nama panggilan, dan akun lain seperti WhatsApp Web. Tombol-tombol bekerja sesuai item yang dipilih:

- `Kirim pesan` membuka chat dengan orang tersebut. Jika kontak punya lebih dari satu nomor WhatsApp, aplikasi menanyakan nomor mana yang dipakai.
- `Kirim Email` membuka aplikasi email untuk alamat email. `Buka di Peta` membuka alamat di Google Maps.
- `Salin` menyalin nomor, alamat, atau nama yang dipilih.
- `Simpan Kontak` membuka formulir kontak yang sudah terisi nama dan nomor. Jika sudah tersimpan, tombolnya menjadi `Edit Kontak`. Fitur ini memerlukan nomor WhatsApp pada kartu kontak.
- `Lihat Bisnis` muncul untuk kontak bisnis untuk membuka chat dan info bisnisnya.
- `Tambahkan ke Grup` muncul di grup tempat Anda menjadi admin dan orang tersebut belum menjadi anggota. Jika diaktifkan WhatsApp pada akun Anda, aplikasi juga menanyakan apakah ingin mengirimkan pesan terbaru grup kepadanya.

Hanya nomor yang ditandai sebagai nomor WhatsApp oleh ponsel pengirim yang dapat dikirimi pesan, sama seperti WhatsApp Web. Nomor lainnya hanya ditampilkan.

Menu aksi kartu kontak menyediakan `Kirim Pesan ke Kontak`, `Lihat Kontak...`, dan `Unduh Kontak...` untuk menyimpannya sebagai file `.vcf`. Jika whatSnap tidak bisa membaca kartu kontak, aplikasi menawarkan pengunduhan agar bisa dibuka di aplikasi lain.

### Mode Seleksi
Dalam mode seleksi, `Spasi` memilih atau membatalkan pilihan pesan. whatSnap mengumumkan "Mode seleksi" saat masuk dan "1 pesan dipilih", "2 pesan dipilih", dan seterusnya setiap kali pilihan berubah. Bilah seleksi menampilkan jumlah pesan terpilih beserta tombol aksi (termasuk `Teruskan`, `Hapus`, `Batal`). Untuk keluar dari mode seleksi, tekan `Ctrl+Spasi` atau `Escape`. `Escape` juga berfungsi saat fokus berada di tombol bilah seleksi.

Foto dan video yang dikirim sebagai album tampil sebagai satu item, demikian pula empat atau lebih foto/video tanpa keterangan dari pengirim yang sama dalam rentang sepuluh menit seperti di WhatsApp Web. Album tampil seperti `Album: 4 foto` beserta reaksi keseluruhannya. Tekan Enter atau pilih `Buka album` untuk melihat rinciannya seperti `Foto 2 dari 4`. Di daftar album, Panah Atas dan Bawah berpindah item, Enter membuka (atau mengunduh) item, `Simpan sebagai...` menyimpannya, dan Escape kembali ke daftar pesan.

### Menulis Pesan
Ketik pesan Anda di kotak pesan. Jika `Enter untuk mengirim` aktif di Pengaturan, `Enter` mengirim pesan dan `Shift+Enter` membuat baris baru. Jika nonaktif, gunakan tombol `Kirim pesan`. whatSnap tidak membacakan kembali pesan Anda sendiri saat dikirim.

Pesan baru di chat yang terbuka dibacakan otomatis. Untuk mematikannya di semua chat, matikan `Bacakan pesan baru di chat yang terbuka` di tab Notifikasi pada Pengaturan. Untuk satu chat saja, gunakan pengaturan notifikasi chat tersebut atau tekan `Alt+L`. Pesan yang Anda kirim sendiri tidak dibacakan kecuali Anda mengaktifkan `Bacakan juga pesan terkirim Anda sendiri`.

- Untuk membalas, tekan `R` pada pesan. Kutipan tampil di atas kotak pesan. Untuk menghapusnya, gunakan `Hapus kutipan` atau tekan `Escape`.
- Untuk membalas pesan grup secara pribadi ke pengirimnya, pilih `Balas secara pribadi` dari menu aksi pesan. whatSnap membuka chat pribadi dengan pengirim tersebut lengkap dengan kutipan pesan grup seperti WhatsApp Web. Opsi ini tidak muncul pada pesan Anda sendiri, dan di grup pengumuman komunitas hanya muncul untuk kontak Anda kecuali Anda admin komunitas.
- Untuk mengedit, tekan `E` pada pesan Anda. Saat kotak pesan kosong, `Panah Atas` langsung mengedit pesan terakhir Anda seperti WhatsApp di ponsel dan Windows. Hanya pesan paling terakhir yang dapat diedit dengan cara ini selama masih dalam batas waktu edit WhatsApp. Opsi ini bisa dimatikan lewat `Panah Atas di kotak pesan kosong mengedit pesan terakhir Anda` di tab Chat pada Pengaturan. Tekan `Escape` atau `Batalkan edit` untuk batal.
- Untuk menyebut seseorang di grup, ketik `@` diikuti awal namanya.
- Saat mengetik tautan, whatSnap menampilkan pratinjaunya di atas kotak pesan setelah Anda berhenti mengetik seperti WA Web. Tekan `Shift+Tab` dari kotak pesan untuk mencapainya: pembaca layar membacakan "Pratinjau tautan:", judul dan deskripsi, lalu "Hapus". Tekan tombol tersebut untuk mengirim pesan tanpa pratinjau. Kotak pesan membesar otomatis hingga enam baris saat Anda mengetik.
- `Alt+Shift+E` membuka panel emoji. `Alt+Shift+S` membuka stiker. Di panel emoji, `Panah Bawah` di kolom pencarian berpindah ke daftar hasil.
- Untuk mencari emoji sambil mengetik seperti WA Web, ketik `:` diikuti minimal dua huruf namanya, misalnya `:smi` atau `:white cane`. Daftar hingga 10 emoji muncul di bawah kotak pesan. Gunakan `Panah Atas` dan `Panah Bawah` untuk memilih, `Enter` atau `Tab` untuk menyisipkan, dan `Escape` untuk menutup.
- Untuk memformat teks seperti WA Web, sorot teks lalu tekan `Ctrl+B` (tebal), `Ctrl+I` (miring), `Ctrl+Shift+X` (coret), atau `Ctrl+Shift+I` (kode sebaris). Tekan lagi untuk menghapus format. Tanpa teks yang disorot, tanda format disisipkan dengan kursor di tengahnya.

### Pemeriksaan Ejaan
whatSnap memakai pemeriksa ejaan Windows. Tekan `F7` untuk memilih kata salah eja berikutnya dan mendengar sarannya. Tekan tombol Applications pada kata yang salah eja untuk melihat saran, `Tambah ke Kamus`, dan `Abaikan`. Untuk mendengar pemberitahuan saat salah eja, aktifkan `Beri tahu saat kata yang diketik salah eja` di Pengaturan.

### Ganti Teks dengan Emoji
Jika pengaturan ini aktif, whatSnap mengganti beberapa teks menjadi emoji saat diketik, misalnya `:-)` atau `(y)`. Tekan `Backspace` segera setelahnya untuk mengembalikannya. Untuk melihat daftar lengkapnya, pilih `Ganti Teks dengan Emoji: Lihat Bantuan...` di tab Chat pada Pengaturan.

### Mengirim File
Tekan `Tambah lampiran`, atau `Alt+A` seperti WA Web, untuk membuka menu:

- `Dokumen`: kirim file apa pun sebagai dokumen (foto tetap pada kualitas penuh).
- `Foto & video`
- `Audio`: kirim file audio yang diputar langsung di chat.
- `Kontak`
- `Polling`: buat polling atau kuis.
- `Acara`
- `Stiker`

Sebelum mengirim, Anda bisa menambah keterangan dan file tambahan. Untuk mengirim foto atau video sekali lihat, centang `Sekali lihat`. Pada satu foto atau video, tombol `Jadwalkan...` mengirimnya nanti jika fitur penjadwalan media aktif di akun Anda.

### Polling
`Tambah lampiran -> Polling` membuka dialog `Buat polling`. Ketik pertanyaan dan opsi jawaban, satu per baris. `Izinkan beberapa jawaban` aktif secara bawaan. `Kuis` membuat kuis dengan satu jawaban benar. Jika WhatsApp mengaktifkannya di akun Anda, dua opsi tambahan muncul (kecuali di saluran dan kuis):

- `Sembunyikan nama pemilih`: peserta melihat jumlah suara tanpa melihat siapa yang memilih.
- `Berakhir:`: menghentikan pemungutan suara setelah 1 jam, 8 jam, 24 jam, 3 hari, atau 7 hari. Di chat dengan pesan sementara, polling harus berakhir sebelum pesan hilang.

Jika polling telah berakhir, menekan `V` mengumumkan "Polling ini telah berakhir." Polling dari orang lain menampilkan waktu berakhirnya, dan opsi yang ditambahkan peserta lain mencantumkan siapa yang menambahkannya. Selama 15 menit setelah mengirim polling, `Edit pertanyaan polling...` di menu aksi memungkinkan Anda mengubah pertanyaannya jika fitur tersebut aktif di akun Anda.

Anda juga bisa menyeret file dari File Explorer ke chat yang terbuka, atau menempelkannya dengan `Ctrl+V` di kotak pesan maupun Daftar Pesan. Tangkapan layar (`Print Screen` atau `Windows+Shift+S`) atau gambar yang disalin dengan "Salin gambar" dapat ditempel langsung sebagai PNG bernama tanggal dan waktu. Jika Anda menyalin teks yang membawa gambar dirinya sendiri seperti dari Word, `Ctrl+V` menempelkan teksnya.

### Pesan Suara

| Tombol | Aksi |
|---|---|
| `Ctrl+Shift+R` | Mulai merekam. |
| `Alt+P` | Jeda atau lanjutkan rekaman. |
| `Alt+Shift+P` | Saat dijeda, putar atau jeda pratinjau rekaman sejauh ini. |
| `Alt+D` atau `Escape` | Buang rekaman. |
| `Ctrl+Enter` | Kirim pesan suara. |

Anda juga bisa memakai tombol `Rekam pesan suara`, `Jeda rekaman`, `Putar pratinjau`, `Kirim pesan suara`, dan `Buang pesan suara`. Membuka chat lain saat merekam akan membuang rekaman. Centang `Sekali lihat` sebelum mengirim untuk mengirim pesan suara sekali lihat.

### Aksi Chat Lainnya
Menu Percakapan menyediakan aksi tambahan untuk chat aktif dan hanya menampilkan yang relevan. Saat fokus berada di daftar chat, pintasan untuk `Bisukan Chat`, `Arsipkan Chat`, `Sematkan Chat`, `Kunci Chat`, dan `Tandai Belum Dibaca` berlaku pada chat terpilih di daftar seperti WhatsApp Web:

- `Cari dalam Chat` (`Ctrl+Shift+F`). `Escape` menutup pencarian dan kembali ke Daftar Pesan.
- `Buka Tanggal...`: meminta tanggal dengan format tahun-bulan-hari, seperti `2026-03-27`, lalu menuju pesan pertama pada atau setelah hari itu.
- `Pesan Tersemat...`, tidak tersedia di daftar siaran.
- `Katalog Bisnis...`, hanya pada chat bisnis.
- `Jadwalkan Pesan...` (`Ctrl+Shift+T`) dan `Pesan Terjadwal...` (`Ctrl+Shift+K`), di chat pribadi dan grup. Lihat Pesan Terjadwal di bawah.
- `Bisukan Chat` (`Ctrl+Shift+M`)
- `Arsipkan Chat` (`Ctrl+Shift+E`)
- `Sematkan Chat` (`Ctrl+Shift+P`)
- `Kunci Chat` (`Ctrl+L`)
- `Tandai Belum Dibaca` (`Ctrl+Shift+U`)
- `Pesan Sementara...`, tidak tersedia di saluran.
- `Privasi Chat Lanjutan...`, tidak tersedia di saluran atau daftar siaran.
- `Laporkan...`, tidak tersedia di saluran atau daftar siaran.
- `Blokir atau Buka Blokir Kontak`, hanya di chat pribadi.
- `Beri Bintang Pesan` (`Alt+8`)

### Pesan Terjadwal
Seperti di WhatsApp Web, Anda bisa menulis pesan sekarang agar dikirim WhatsApp nanti. Server WhatsApp mengirimkannya pada waktu yang dipilih meskipun whatSnap atau komputer Anda mati. Fitur ini berfungsi di chat pribadi dan grup.

- `Percakapan -> Jadwalkan Pesan...` (`Ctrl+Shift+T`) membuka dialog `Jadwalkan pesan`. Kolom `Pesan` otomatis terisi teks yang sedang Anda ketik di kotak pesan. Pilih `Tanggal`, `Jam`, dan `Menit` (minimal 10 menit dari sekarang dan maksimal 14 hari ke depan, kecuali server menetapkan batas berbeda). Tekan `Jadwalkan pesan`. Kotak pesan dikosongkan dan chat menampilkan "Anda menjadwalkan pesan".
- `Percakapan -> Pesan Terjadwal...` (`Ctrl+Shift+K`) menampilkan daftar pesan terjadwal beserta waktu pengirimannya. Pilih satu pesan untuk memakai `Kirim sekarang`, `Hapus` (atau tombol `Delete`) untuk membatalkan jadwal, atau `Salin teks`. Pesan yang gagal dikirim ditandai `Tidak terkirim`.
- Setiap chat dapat menampung hingga 30 pesan terjadwal. Di grup, anggota yang bergabung setelah pesan dijadwalkan tidak akan menerimanya.
- Pesan yang dijadwalkan orang lain muncul di chat saat WhatsApp mengirimkannya.
- Jika WhatsApp mengizinkan penjadwalan foto dan video di akun Anda, lampirkan satu foto atau video lalu tekan `Jadwalkan...` di dialog lampiran. Keterangan bersifat opsional.
- Jika WhatsApp belum mengaktifkan penjadwalan untuk akun Anda, whatSnap memberi tahu dan menyembunyikan menu terkait.

### Tab Ringkasan
Info Kontak (`Alt+I` di chat pribadi) dan Info Grup terbuka pada tab `Ringkasan` seperti halaman info WhatsApp Web. Di grup, bagian atas menampilkan kolom `Nama grup` dan `Deskripsi grup`, tombol `Simpan nama dan deskripsi`, serta tombol `Ubah foto grup...` dan `Hapus foto grup...`. Jika hanya admin yang boleh mengedit info grup dan Anda bukan admin, kolom menjadi baca-saja dan tombol disembunyikan. Di bawahnya terdapat ringkasan chat dan item yang sesuai:

- `Detail kontak...` (khusus chat pribadi): membuka jendela berisi nama, nomor telepon, teks info, serta tombol `Panggilan suara`, `Panggilan video`, `Edit kontak`, dan `Hapus kontak`.
- `Kunci chat ini`: sakelar untuk mengunci chat.
- `Chat dibatasi (diubah di ponsel Anda)`: hanya tampil jika chat dibatasi. Seperti WhatsApp Web, opsi ini selalu nonaktif karena hanya bisa diubah di ponsel. Selama dibatasi, pesan baru tetap di ponsel: whatSnap tidak menampilkannya dan kotak pesan diganti tombol `Untuk mengirim dan menerima pesan baru di chat ini, gunakan ponsel utama Anda. Pelajari selengkapnya` yang membuka halaman bantuan WhatsApp.
- `Pengaturan notifikasi...`, `Pesan sementara...` (tidak di saluran), dan `Privasi chat lanjutan...` (tidak di saluran atau daftar siaran).
- `Pesan berbintang`: membuka daftar Pesan Berbintang.
- `Ekspor chat...`, `Bersihkan chat...`, `Blokir kontak...` atau `Buka blokir kontak` (khusus chat pribadi), `Laporkan...`, dan `Hapus chat...`.

### Info Grup
Tekan `Alt+I` di dalam grup untuk membuka informasinya. Tab Anggota menyediakan kotak pencarian, daftar anggota, tombol `Tambah anggota`, `Tautan undangan...`, dan `Permintaan bergabung...` jika Anda admin, serta `Lihat perubahan anggota` untuk semua orang (menampilkan riwayat siapa yang bergabung, keluar, ditambahkan, atau dikeluarkan dari yang terbaru). Tekan `Enter`, tombol Applications, atau `Shift+F10` pada anggota untuk membuka menunya:

- `Kirim pesan` diikuti nama anggota untuk membuka chat pribadi dengannya.
- `Info kontak` untuk melihat info, menelepon, atau menyimpannya.
- `Tambahkan ke kontak` jika belum tersimpan.
- `Jadikan admin grup` jika Anda admin dan mereka belum. whatSnap meminta konfirmasi terlebih dahulu.
- `Keluarkan` jika Anda admin. Pembuat grup tidak dapat dikeluarkan. whatSnap meminta konfirmasi terlebih dahulu.
- `Berhentikan sebagai admin` jika Anda dan mereka sama-sama admin (kecuali pembuat grup).
- `Verifikasi kode keamanan` untuk selain diri sendiri. Menampilkan 60 angka dan kode QR pembanding. `Salin kode` menyalin angkanya.
- `Kirim riwayat pesan` untuk anggota yang bergabung dalam 30 hari terakhir dan belum menerimanya, jika Anda admin atau grup mengizinkan semua anggota berbagi riwayat. Mengirim hingga 100 pesan dari 30 hari sebelum bergabung setelah konfirmasi.
- `Edit tag anggota` pada nama Anda sendiri untuk langsung menuju kolom `Tag Anda di grup ini`.

## Panggilan
Untuk menelepon, buka chat lalu tekan `Panggil` atau `Panggilan video`. Anda juga bisa menelepon dari bagian Panggilan atau menekan `Enter` pada riwayat panggilan di Daftar Pesan.

Saat menelepon seseorang, jendela panggilan menampilkan nama dan nomor teleponnya jika diketahui. Di bawahnya tampil status panggilan seperti WhatsApp: `Memanggil...` hingga ponsel tujuan menerima, lalu `Berdering...`, dan `Menghubungkan...` saat dijawab.

Saat panggilan masuk, jendela panggilan terbuka dan nada dering berbunyi. Tekan `Alt+Shift+Y` untuk menjawab atau `Alt+Shift+N` untuk menolak. Kedua pintasan ini bekerja dari program apa pun selama panggilan berdering. Jika ada program lain memakai pintasan tersebut, whatSnap memberi tahu Anda. `Tutup sementara` (atau `Escape`) menutup jendela panggilan dan membisukan dering, tetapi panggilan tetap berdering: bilah di atas jendela utama lalu menampilkan `Buka jendela panggilan`, `Jawab`, dan `Tolak`. Setelah panggilan berakhir, jendela panggilan menampilkan `Telepon balik` dan `Tutup`.

Jika seseorang menelepon saat Anda sudah dalam panggilan, panggilan tidak langsung ditolak: whatSnap menyebutkan siapa yang menelepon dan memutar nada panggilan tunggu (dua bunyi bip pendek). Jendela panggilan lalu menampilkan `Akhiri panggilan dan jawab` serta `Tolak panggilan tunggu`, dan `Alt+Shift+Y` / `Alt+Shift+N` melakukan hal yang sama. Jika panggilan aktif berakhir duluan, panggilan tunggu berdering seperti panggilan biasa. Hanya satu panggilan tunggu yang didukung; penelepon ketiga mendengar nada sibuk.

Jendela panggilan memiliki tombol berikut:

- `Bisukan mikrofon`
- `Nyalakan kamera`
- `Bagikan layar`
- `Pengaturan perangkat`
- `Tambah peserta`
- `Angkat tangan`
- `Reaksi...`
- `Akhiri panggilan`

Di jendela panggilan, `Ctrl+Shift+V` menyalakan/mematikan kamera, `Ctrl+Shift+S` memulai/menghentikan berbagi layar, `Ctrl+Shift+M` membisukan/membunyikan mikrofon, dan `Ctrl+Shift+D` membuka/menutup pengaturan perangkat. Pada panggilan dengan bisnis yang punya menu telepon, mengetik angka, `*`, atau `#` menekan tombol tersebut di menu. Di Pengaturan, Input & Output, `Bisukan mikrofon secara bawaan saat menelepon atau bergabung panggilan` memulai setiap panggilan dalam kondisi bisu; `Matikan semua pemrosesan suara dalam panggilan` mengirim audio mikrofon apa adanya dan memutar suara lawan bicara tanpa pemrosesan (langsung berlaku termasuk saat panggilan berjalan, dan Batal atau Escape mengembalikannya); `Kirim stereo dalam panggilan (eksperimental)` mengirim kanal kiri dan kanan terpisah saat berbagi audio layar atau dari mikrofon stereo ketika pemrosesan suara mati (hanya pengguna whatSnap lain yang mendengarnya dalam stereo; aplikasi resmi WhatsApp memutarnya mono); dan `Tampilkan kontak sering dihubungi di tab Panggilan` menyembunyikan atau menampilkan daftar tersebut. Saat berbagi layar beserta suaranya, volume layar diturunkan otomatis ketika Anda berbicara agar suara Anda tetap terdengar jelas. Baik di jendela utama maupun jendela panggilan, `Ctrl+M` membisukan/membunyikan mikrofon dan `Ctrl+W` mengakhiri panggilan.

Di panggilan grup, daftar Peserta menunjukkan siapa saja yang berada di panggilan dan siapa yang dibisukan. Seperti di WhatsApp, siapa pun dapat menekan `Bisukan` untuk membisukan peserta terpilih; tombol nonaktif jika sudah bisu. `Keluarkan` hanya muncul di panggilan dari tautan yang Anda buat atau kelola sebagai admin. Jika peserta belum bergabung (misalnya tidak menjawab atau menolak), tombol `Deringkan` memanggil mereka lagi, dan berubah menjadi `Hentikan dering` selagi berdering. Di panggilan dari tautan buatan Anda, `Setujui peserta baru` menahan peserta di ruang tunggu hingga Anda memilih `Izinkan masuk` atau `Jangan izinkan`. Anda juga dapat memilih mikrofon, speaker, dan kamera langsung di jendela panggilan.

### Menghapus Panggilan
Di bagian Panggilan, pilih panggilan di bawah Panggilan terbaru lalu tekan `Delete`, atau buka menu konteks dan pilih `Hapus panggilan`. Untuk menghapus semua riwayat panggilan, pilih `Bersihkan log panggilan...` pada menu yang sama. Penghapusan ini juga tersinkronisasi ke perangkat tertaut Anda lainnya seperti WhatsApp Web.

### Tautan Panggilan
- `Panggilan -> Buat Tautan Panggilan...` membuat tautan yang bisa dipakai siapa saja untuk bergabung. Di jendelanya, `Setujui peserta baru` menahan peserta hingga Anda mengizinkannya seperti di WhatsApp Web.
- `Panggilan -> Gabung Tautan Panggilan...` bergabung ke panggilan lewat tautan.
- Seperti WhatsApp Web, Anda menerima notifikasi saat seseorang bergabung lewat tautan Anda atau menunggu persetujuan.

## Status
Bagian Status menampilkan pembaruan status kontak Anda, satu baris per orang seperti WhatsApp Web. Status Anda sendiri tampil paling atas sebagai `Status saya`, diikuti bagian `Pembaruan terbaru` (belum dilihat), `Pembaruan dilihat`, dan `Pembaruan dibisukan`. Setiap baris menyebut jumlah status yang diposting, jumlah yang baru, serta waktu status terbaru.

Tekan `Enter` pada sebuah baris untuk membuka penampil status. Penampil dimulai dari status pertama yang belum Anda lihat dan memutar status satu per satu. Setelah status terakhir satu orang selesai, penampil berlanjut ke orang berikutnya dalam bagian yang sama. `Status saya` hanya memutar status Anda sendiri.

| Tombol | Aksi |
|---|---|
| `Panah Kiri` | Menuju pembaruan sebelumnya. |
| `Panah Kanan` | Menuju pembaruan berikutnya. |
| `Spasi` | Jeda atau lanjutkan. |
| `H` | Sukai status dengan hati hijau, atau batalkan suka. `Alt+L` melakukan hal yang sama. |
| `Escape` | Tutup penampil. |

Di dalam penampil, Anda dapat menyukai, membalas, bereaksi, membuka chat, dan membisukan pengirimnya. `Suka` mengirim hati hijau yang hanya dilihat oleh pembuat status, seperti tombol suka di WhatsApp Web. Emoji lain mengirim balasan ke chat pengirim. Untuk status Anda sendiri, Anda dapat melihat siapa saja yang sudah melihatnya dan menghapusnya. Menu konteks baris di daftar Status menyediakan aksi yang sama. Pada `Status saya`, jika ada lebih dari satu status, `Dilihat oleh...` dan `Hapus...` menanyakan status mana yang dimaksud.

Jika WhatsApp mengaktifkan status saluran di akun Anda, pembaruan status dari saluran yang Anda ikuti tampil setelah daftar kontak dengan keterangan `(saluran)` di belakang namanya.

Untuk memposting status, gunakan `Posting Pembaruan Status...` lalu pilih teks, foto atau video, atau suara, atau gunakan `Posting Status Foto/Video...`. Untuk status suara, jendela perekam terbuka terpisah: tekan `Rekam`, bicara hingga 30 detik, tekan `Berhenti`, pilih warna latar bila diinginkan, lalu tekan `Posting Status` (atau `Ctrl+Enter`). WhatsApp Web belum dapat memposting status suara, sehingga whatSnap mengirimkannya menggunakan format yang sama dengan ponsel.

## Saluran dan Komunitas
- Bagian Saluran menampilkan saluran yang Anda ikuti. Gunakan `Cari saluran...` untuk mencari saluran baru, dan `Buat saluran...` untuk membuat saluran sendiri.
- Bagian Komunitas menampilkan komunitas Anda. Buka info komunitas untuk melihat daftar grup di dalamnya dan bergabung.

## Pemutar Video
Video dan penampil status menggunakan pemutar video bawaan whatSnap. Tombol berikut berfungsi di dalam pemutar:

| Tombol | Aksi |
|---|---|
| `K` atau `Spasi` | Putar atau jeda. |
| `J` | Mundur 10 detik. |
| `L` | Maju 10 detik. |
| `M` | Bisukan atau bunyikan. |
| `T` | Umumkan waktu pemutaran saat ini. |

Pada penggeser Posisi, tombol panah berpindah 5 detik, `Page Up` dan `Page Down` berpindah 30 detik, serta `Home` dan `End` melompat ke awal atau akhir. Pada penggeser Volume, tombol panah mengubah volume sebesar 10%.

## Koneksi
whatSnap memberi tahu Anda saat koneksi ke WhatsApp terputus dan saat tersambung kembali. Untuk mencoba menyambung ulang seketika, tekan `F5` (`Akun -> Sambungkan Ulang Sekarang`).

## Visibilitas Jendela dan Baki Sistem
- Saat `Tampilkan ikon di area notifikasi` aktif, menutup jendela akan menyembunyikan whatSnap ke baki sistem. whatSnap tetap menerima pesan dan panggilan.
- Ikon baki menampilkan jumlah pesan belum dibaca dan memiliki dua item menu:
  - `Buka whatSnap`
  - `Keluar`
- Hanya satu salinan whatSnap yang berjalan. Jika Anda membukanya lagi, jendela yang sudah berjalan akan ditampilkan ke depan.

## Pengaturan
Untuk membuka Pengaturan, tekan `Ctrl+,` (`Akun -> Pengaturan...`). Sebagian pengaturan tersinkronisasi dengan WhatsApp di ponsel dan perangkat tertaut lainnya, sehingga baru dapat diubah setelah whatSnap menerimanya dari WhatsApp.

Pengaturan memiliki sembilan tab: Umum, Akun & Profil, Privasi, Chat, Notifikasi, Personalisasi, Aksesibilitas, Input & Output, serta Penyimpanan & Media. Setiap tab mengelompokkan pengaturannya di bawah judul singkat.

### Tab Umum
- `Jalankan whatSnap saat Windows dimulai`: whatSnap berjalan di latar belakang tanpa membuka jendela. Aplikasi tetap terhubung, menyinkronkan pesan, dan memberi notifikasi seperti biasa; buka lewat ikon baki atau dengan menjalankan whatSnap lagi.
- `Tampilkan ikon di area notifikasi; menutup jendela akan meminimalkannya ke sana`
- `Mulai dalam layar penuh (maximized)`
- `Periksa pembaruan saat whatSnap dimulai`
- `Pencatatan log backend terperinci, untuk pemecahan masalah koneksi`: perubahan berlaku saat whatSnap dibuka berikutnya.
- `Pintasan Keyboard...`
- `Tambahkan whatSnap ke Menu Bagikan Windows...`
- `Cadangkan Pengaturan...`, `Pulihkan Pengaturan...`, dan `Atur Ulang Semua Pengaturan ke Bawaan...`

### Tab Akun & Profil
- `Ubah Foto Profil...` dan `Hapus Foto Profil...`
- `Nama Tampilan`
- `Info (About)`, lengkap dengan `Hapus Info Setelah`.
- `Nomor Telepon`
- `Nama Pengguna`: muncul setelah WhatsApp mengaktifkan nama pengguna di akun Anda. `Buat Nama Pengguna...` atau `Ubah Nama Pengguna...` memeriksa ketersediaan nama saat Anda mengetik. `Hapus Nama Pengguna...` menghapusnya. `Tambah Kunci Nama Pengguna...`, `Ubah Kunci Nama Pengguna...`, dan `Hapus Kunci Nama Pengguna...` mengatur kunci yang diperlukan orang yang tidak menyimpan nomor Anda untuk menghubungi lewat nama pengguna. Nama pengguna yang dipesan atau tertaut akun lain hanya bisa diubah di ponsel.
- `Tampilkan notifikasi keamanan`: menampilkan catatan di chat saat kode keamanan kontak berubah.
- `Akun tertaut`: daftar akun Anda dengan `Beralih`, `Tambah Akun...`, `Ubah Nama...`, `Notifikasi...`, dan `Hapus...`. Lihat [Beberapa Akun](#beberapa-akun).
- `Keluar dari Akun Aktif...`: mengeluarkan akun yang sedang tampil di komputer ini, sama seperti `Akun -> Keluar`. Meminta konfirmasi terlebih dahulu.

### Tab Privasi
- `Timer Pesan Bawaan untuk Chat Baru`
- `Siapa yang Dapat Melihat Terakhir Dilihat Saya`
- `Siapa yang Dapat Melihat Saat Saya Online`
- `Siapa yang Dapat Melihat Foto Profil Saya`
- `Siapa yang Dapat Melihat Info Saya`
- `Laporan dibaca`: jika mati, Anda tidak mengirim atau menerima centang biru. Di grup, laporan dibaca selalu dikirim.
- `Pilih Siapa yang Dapat Melihat Pembaruan Status Saya...`
- `Siapa yang Dapat Menambahkan Saya ke Grup`
- `Bisukan Penelepon Tidak Dikenal`
- `Lindungi alamat IP saat panggilan`: panggilan selalu melalui server WhatsApp agar lawan bicara tidak melihat alamat IP Anda. Sama seperti sakelar di ponsel dan WhatsApp Web.
- Kunci Chat: `Kunci Ulang Chat Saat Diam Selama`, `Kunci ulang chat saat whatSnap diminimalkan atau disembunyikan`, `Beri notifikasi untuk pesan di chat terkunci saat masih terkunci`, dan `Selalu tampilkan tombol Chat Terkunci, meskipun chat terkunci disembunyikan di ponsel`.
- `Matikan pratinjau tautan`: tautan yang Anda kirim tidak disertai pratinjau di semua perangkat Anda.
- `Kelola Kontak Diblokir...`: daftar yang sama dengan `Kontak Diblokir...` di menu, terbuka di atas jendela Pengaturan.

Pilihan untuk pengaturan "Siapa yang dapat" adalah Semua Orang, Kontak Saya, Kontak Saya Kecuali..., dan Tidak Ada. Saat memilih Kontak Saya Kecuali..., gunakan tombol di bawahnya untuk memilih kontak.

### Tab Chat
- `Enter untuk mengirim`
- `Sembunyikan nomor telepon di grup`: jika peserta grup tidak tersimpan di kontak dan tidak memiliki nama profil WhatsApp, whatSnap membacakannya sebagai `Anggota tidak dikenal` alih-alih nomor teleponnya. Berlaku di pesan, balasan, daftar chat, dan notifikasi. Bawaannya nonaktif. Peserta yang punya nama profil tetap menampilkan namanya.
- `Mengetik huruf di daftar pesan memulai pesan`: tombol huruf di Daftar Pesan lalu memerlukan `Alt`.
- `Pertahankan posisi saya di daftar pesan alih-alih melompat ke pesan terbaru`: saat mengirim atau menghapus pesan, posisi daftar tidak melompat. Saat kembali ke chat yang sebelumnya dibuka, whatSnap kembali ke pesan terakhir yang Anda baca, kecuali Anda sudah di pesan paling baru atau ada pesan baru masuk (yang langsung menuju pesan belum dibaca pertama). Posisi diingat hingga whatSnap ditutup.
- `Page Up dan Page Down di daftar chat dan daftar pesan berpindah sebesar`: satu layar (bawaan), atau 5, 10, 20, atau 50 item.
- `Buka chat di kotak pesan, bukan di daftar pesan`: bawaannya nonaktif.
- `Panah Atas di kotak pesan kosong mengedit pesan terakhir Anda`: bawaannya aktif.
- `Ganti teks dengan emoji saat mengetik`, dan `Ganti Teks dengan Emoji: Lihat Bantuan...` untuk daftar lengkapnya.
- `Tekan Ctrl+1 hingga Ctrl+0 pada pesan untuk bereaksi dengan reaksi cepat Anda`: bawaannya aktif.
- `Tampilkan tombol Lihat reaksi setelah pesan dalam urutan Tab`: bawaannya aktif.
- `Umumkan reaksi masuk di chat yang terbuka`: bawaannya aktif.
- `Cara reaksi dibacakan di chat`: ringkasan saat 4 atau lebih di grup (bawaan), selalu ringkasan jumlah, atau selalu setiap orang.
- `Sesuaikan Reaksi Cepat (Ctrl+1 hingga Ctrl+0)...`: pilih emoji untuk masing-masing tombol.
- `Putar pesan suara berikutnya secara otomatis`
- `Kecepatan pemutaran bawaan`
- `Mundur dan maju di pesan suara sebesar`: dari 2 detik hingga 1 menit (bawaannya 5 detik).
- `Periksa ejaan di kotak pesan`
- `Beri tahu saat kata yang diketik salah eja`
- `Putar pembaruan status berikutnya secara otomatis`
- Chat Baru & Kontak: `Sembunyikan nomor telepon untuk kontak tersimpan`, `Tampilkan Info (status) kontak di Chat Baru`, `Otomatis periksa nomor telepon belum tersimpan di WhatsApp saat mengetik`, dan `Tampilkan chat terbaru terlebih dahulu di Chat Baru`.

### Tab Notifikasi
- `Notifikasi pesan`
- `Tampilkan pratinjau`: menampilkan teks pesan di notifikasi.
- `Notifikasi reaksi`
- `Suara masuk`
- `Nada notifikasi pesan`: `Bawaan`, `Peringatan 1` sampai `Peringatan 10`, atau `File suara khusus`. Setiap nada diputar saat dipilih. Untuk file khusus, tekan Tab ke tombol `Pilih File Nada Pesan`. Nada khusus diputar maksimal 10 detik dan tidak dibagikan ke komputer lain.
- `Suara keluar`
- `Notifikasi grup`
- `Suara grup`
- `Nada notifikasi grup`
- `Notifikasi panggilan`
- `Suara panggilan masuk`: memutar nada dering untuk panggilan masuk.
- `Nada dering panggilan` dan `Nada dering panggilan grup`: `WhatsApp`, nada dering bawaan Windows (`Windows Ring 1` hingga `10` dan `Windows Alarm 1` hingga `10`), atau `File suara khusus` disertai tombol `Pilih File ...`. Nada dering berulang sampai Anda menjawab atau panggilan berhenti.
- `Tanpa suara pesan saat mode Jangan Ganggu Windows, game layar penuh, atau presentasi aktif`

Cara akun yang tidak sedang tampil memberi tahu Anda diatur per akun di dialog Akun.

### Tab Personalisasi
- `Pilih Tema`: Bawaan Sistem, Terang, atau Gelap. Bawaan Sistem mengikuti mode terang/gelap Windows. Saat Kontras Tinggi Windows aktif, whatSnap memakai warna sistem tersebut. Jika Anda menyalakan/mematikan Kontras Tinggi saat whatSnap terbuka, aplikasi menawarkan untuk memulai ulang agar warnanya mengikuti.
- `Pilih Bahasa`
- `Format Waktu`
- `Tampilkan kontak sering dihubungi di tab Panggilan`
- `Tampilkan tombol untuk mengirim pesan ke Meta AI di Chat Baru`
- `Templat judul jendela` dan `Templat daftar chat`. Lihat bagian Templat di bawah.
- `Atur Ulang Templat ke Bawaan`

#### Templat
Templat mengatur teks apa saja yang tampil pada judul jendela dan setiap baris daftar chat beserta urutannya. Templat memakai sintaks [Jinja2](https://jinja.palletsprojects.com/en/stable/templates/), seperti Fedra.

- Edit kolom `Templat judul jendela` dan `Templat daftar chat`.
- Untuk mengembalikan keduanya ke bawaan, tekan `Atur Ulang Templat ke Bawaan`.

whatSnap merender templat daftar chat setiap kali daftar berubah, dan templat judul jendela setiap kali judul berubah. Jika ada kesalahan sintaks, menekan `OK` menampilkan pesan kesalahannya dan menjaga jendela Pengaturan tetap terbuka. Jika kolom dikosongkan, templat bawaan akan dipakai.

##### Variabel yang Tersedia

| Variabel | Nilai |
|---|---|
| `{{ name }}` | Nama chat. Khusus templat daftar chat. |
| `{{ tags }}` | Tag chat, misalnya `[Disematkan] [Dibisukan]`, atau kosong. Khusus templat daftar chat. |
| `{{ unread }}` | Misalnya `2 pesan belum dibaca, 1 sebutan`, atau kosong. Khusus templat daftar chat. |
| `{{ time }}` | Waktu pesan terakhir, misalnya `10:02` atau `Kemarin`, atau kosong. Khusus templat daftar chat. |
| `{{ message }}` | Pesan terakhir, dengan `Anda:` atau nama pengirim di grup, atau draf Anda berupa `Draf:` diikuti teksnya, atau kosong. Khusus templat daftar chat. |
| `{{ app }}` | Nama aplikasi, `whatSnap`. Khusus templat judul jendela. |
| `{{ chat }}` | Nama chat yang terbuka, atau kosong. Khusus templat judul jendela. |
| `{{ account }}` | Nama akun aktif saat menggunakan lebih dari satu akun, atau kosong. Khusus templat judul jendela. |
| `{{ unread_elsewhere }}` | Misalnya `3 chat belum dibaca di akun lain`, atau kosong. Khusus templat judul jendela. |

##### Kondisi

Untuk menampilkan teks hanya ketika variabel tidak kosong, gunakan blok `{% if %}`:

```
{% if unread %}, {{ unread }}{% endif %}
```

##### Templat Bawaan

Daftar chat:

```
{{ name }}{% if tags %} {{ tags }}{% endif %}{% if unread %} | {{ unread }}{% endif %}{% if time %} | {{ time }}{% endif %}{% if message %} | {{ message }}{% endif %}
```

Judul jendela:

```
{% if chat %}{{ chat }} - {% endif %}{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

##### Contoh

Nama chat, diikuti pesan terakhir, lalu waktu:

```
{{ name }}{% if message %}, {{ message }}{% endif %}{% if time %}, {{ time }}{% endif %}{% if unread %}, {{ unread }}{% endif %}
```

Judul jendela tanpa nama chat yang sedang terbuka:

```
{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

### Tab Aksesibilitas
- `Bacakan pesan di chat yang terbuka`: tiap chat dapat mengubahnya di pengaturan notifikasi chat atau dengan `Alt+L`.
- `Umumkan saat seseorang sedang mengetik`
- `Umumkan saat seseorang sedang merekam pesan suara`

### Tab Input & Output
- `Mikrofon (panggilan dan pesan suara)`
- `Bersihkan suara pesan suara`: mengurangi kebisingan latar belakang dan meratakan volume seperti WhatsApp Web.
- `Kirim pesan suara dalam stereo`: mempertahankan rekaman stereo dari mikrofon stereo. Bawaannya nonaktif karena iPhone mungkin tidak memutar pesan suara stereo.
- `Kamera (panggilan video)`
- `Speaker untuk peringatan dan pesan suara`: digunakan untuk suara notifikasi, nada pesan, dan pesan suara.
- `Speaker untuk panggilan`, lengkap dengan `Uji Speaker Panggilan`.
- `Bisukan mikrofon secara bawaan saat menelepon atau bergabung panggilan`
- `Matikan semua pemrosesan suara dalam panggilan`
- `Kirim stereo dalam panggilan (eksperimental)`
- `Eksperimental: biarkan kamera tetap menyala saat berbagi layar`: perubahan berlaku pada panggilan berikutnya.

### Tab Penyimpanan & Media
- `Unduh foto secara otomatis`
- `Unduh audio secara otomatis`
- `Unduh video secara otomatis`
- `Unduh dokumen secara otomatis`
- Pesan suara selalu diunduh. Media lain hanya diunduh otomatis dari kontak dan dari chat tempat Anda pernah mengirim pesan.
- `Kualitas Unduhan untuk Foto dan Video yang Dikirim dalam HD`: Kualitas Standar atau Kualitas HD. Jika pengirim mengirim dalam HD dan opsi ini di Kualitas HD, whatSnap mengunduh salinan HD.
- `Kualitas Unggahan Media`: Kualitas Standar atau Kualitas HD.
- `Buka Folder Cache Media...` dan `Bersihkan Cache Media...`

## Pintasan Keyboard
Anda dapat mengubah pintasan pada tabel di bawah melalui `Pintasan Keyboard...` di tab Umum pada Pengaturan. Dialog menyediakan tab untuk setiap menu serta tab Pesan untuk tombol di Daftar Pesan. Anda dapat menetapkan pintasan baru, menghapus pintasan, atau mengembalikannya ke bawaan.

### Tombol Tetap
Tombol berikut tidak dapat diubah:

- `Tab` dan `Shift+Tab`: berpindah antar kontrol.
- `Panah Atas`, `Panah Bawah`, `Page Up`, `Page Down`, `Home`, dan `End`: bernavigasi di dalam daftar.
- `Enter`: membuka item yang dipilih.
- `Escape`: di kolom pencarian daftar chat, membersihkan pencarian; di daftar chat saat pencarian aktif, membersihkannya; di pencarian dalam chat, menutup pencarian; saat membalas pesan, menghapus kutipan; selain itu, menutup chat atau menutup dialog.
- `Ctrl+C` dan `Ctrl+V`: salin dan tempel.
- `Shift+F10` atau tombol Applications: membuka menu aksi.
- `Ctrl+Shift+Panah Kiri` dan `Ctrl+Shift+Panah Kanan`: memindahkan urutan bagian di Daftar Navigasi Utama.

### Pintasan Bawaan

| Aksi | Menu | Bawaan |
|---|---|---|
| Pengaturan... | Akun | `Ctrl+,` |
| Akun... | Akun | `Ctrl+Shift+A` |
| Sambungkan Ulang Sekarang | Akun | `F5` |
| Chat | Buka | `Alt+1` |
| Panggilan | Buka | `Alt+2` |
| Status | Buka | `Alt+3` |
| Pesan Berbintang | Buka | `Alt+4` |
| Chat Diarsipkan | Buka | `Alt+5` |
| Komunitas | Buka | `Alt+6` |
| Saluran | Buka | `Alt+7` |
| Chat Baru | Chat | `Ctrl+N` |
| Grup Baru | Chat | `Ctrl+Shift+N` |
| Cari | Chat | `Ctrl+/` |
| Info Chat | Percakapan | `Alt+I` |
| Panggilan Suara | Percakapan | `Alt+Shift+A` |
| Panggilan Video | Percakapan | `Alt+Shift+V` |
| Tambah Lampiran | Percakapan | `Alt+A` |
| Lompat ke Kotak Pesan | Percakapan | `Alt+E` |
| Lompat ke Daftar Pesan | Percakapan | `Alt+M` |
| Umumkan Status Chat | Percakapan | `Alt+T` |
| Bacakan Pesan Baru | Percakapan | `Alt+L` |
| Emoji... | Percakapan | `Alt+Shift+E` |
| Stiker... | Percakapan | `Alt+Shift+S` |
| Kesalahan Ejaan Berikutnya | Percakapan | `F7` |
| Cari dalam Chat | Percakapan | `Ctrl+Shift+F` |
| Jadwalkan Pesan... | Percakapan | `Ctrl+Shift+T` |
| Pesan Terjadwal... | Percakapan | `Ctrl+Shift+K` |
| Bisukan Chat | Percakapan | `Ctrl+Shift+M` |
| Arsipkan Chat | Percakapan | `Ctrl+Shift+E` |
| Sematkan Chat | Percakapan | `Ctrl+Shift+P` |
| Kunci Chat | Percakapan | `Ctrl+L` |
| Tandai Belum Dibaca | Percakapan | `Ctrl+Shift+U` |
| Beri Bintang Pesan | Percakapan | `Alt+8` |
| Mulai Merekam | Tidak ada | `Ctrl+Shift+R` |
| Jeda Rekaman | Tidak ada | `Alt+P` |
| Putar/Jeda Pratinjau Suara | Tidak ada | `Alt+Shift+P` |
| Buang Rekaman Suara | Tidak ada | `Alt+D` |
| Kirim Pesan Suara | Tidak ada | `Ctrl+Enter` |
| Bisukan/Bunyikan Mikrofon | Panggilan | `Ctrl+M` |
| Akhiri Panggilan | Panggilan | `Ctrl+W` |
| Jawab Panggilan Masuk | Panggilan, global | `Alt+Shift+Y` |
| Tolak Panggilan Masuk | Panggilan, global | `Alt+Shift+N` |
| Bacakan status dan waktu saja | Pesan | `T` |
| Balas | Pesan | `R` |
| Edit | Pesan | `E` |
| Beri atau hapus bintang | Pesan | `S` |
| Teruskan | Pesan | `F` |
| Pilih di polling | Pesan | `V` |
| Hapus | Pesan | `Delete` |
| Pesan suara: mundur | Pesan | `J` |
| Pesan suara: maju | Pesan | `L` |
| Pesan suara: berhenti | Pesan | `Shift+Spasi` |
| Pesan suara: lebih lambat | Pesan | `[` |
| Pesan suara: lebih cepat | Pesan | `]` |
| Mode seleksi nyala/mati | Pesan | `Ctrl+Spasi` |
| Lihat Teks Pesan | Pesan | `Shift+Enter` |
| Baca pesan terbaru hingga pesan terbaru ke-10 | Percakapan | `Alt+Shift+1` sampai `Alt+Shift+9`, dan `Alt+Shift+0` untuk ke-10 |

Tombol pada Daftar Pesan hanya aktif saat Daftar Pesan memiliki fokus dan memerlukan modifier yang tepat. Misalnya, `R` membalas pesan, tetapi `Ctrl+R` tidak.

## Berbagi File ke whatSnap
- Di File Explorer, pilih file, lalu gunakan `Kirim ke -> whatSnap`. whatSnap menanyakan chat tujuan. Anda dapat memilih hingga 5 chat dan menambahkan keterangan.
- Untuk memakai menu Bagikan Windows, pilih `Tambahkan whatSnap ke Menu Bagikan Windows...` di tab Umum pada Pengaturan, atau centang opsi terkait saat pemasangan. Persetujuan administrator hanya diperlukan sekali.

## Tautan
whatSnap membuka tautan `whatsapp://`, seperti tombol "Bagikan di WhatsApp" pada halaman web dan tautan `wa.me`. Jika aplikasi lain seperti WhatsApp untuk Windows juga membuka tautan tersebut, pilih whatSnap di `Pengaturan -> Aplikasi -> Aplikasi bawaan` pada Windows.

## Folder Data
- whatSnap menyimpan sesi, pesan, media, dan pengaturan Anda di `%LOCALAPPDATA%\whatSnap`.
- Pengaturan disimpan di `settings.json` dan berlaku bersama untuk semua akun.
- Setiap akun tambahan setelah akun pertama memiliki foldernya sendiri di dalam `accounts` beserta sesi, pesan, dan medianya. Semua akun berbagi folder `logs`. Daftar akun disimpan di `accounts.json`.
- Log tersimpan di folder `logs`. whatSnap menyimpan log sesi saat ini dan sesi sebelumnya. Jika Anda melaporkan masalah, kirimkan log tersebut sebelum menjalankan whatSnap kembali.

Saat Anda menghapus pemasangan whatSnap, penghapus pemasangan menanyakan apakah data Anda juga ingin dihapus. Aplikasi hanya menghapus file buatan whatSnap. File yang Anda simpan ke folder lain seperti Downloads tetap aman.
