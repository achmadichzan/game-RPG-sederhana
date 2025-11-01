# ⚔️ Rust RPG Battle Simulator ⚔️

Selamat datang di Rust RPG Battle! Ini adalah proyek game pertarungan *turn-based* sederhana yang berjalan langsung di terminal Anda. Proyek ini adalah eksplorasi menyenangkan tentang konsep-konsep inti Rust melalui pembuatan game mini.

Saksikan dua karakter saling bertarung secara otomatis, atau ambil alih kendali Pahlawan untuk mengalahkan lawan Anda!

![Contoh Tampilan Game](https://i.imgur.com/gYq8O9U.png) 
*(Anda bisa mengganti URL gambar ini dengan screenshot Anda sendiri nanti)*

---

## 🚀 Fitur Utama

* **Pertarungan Turn-Based:** Sistem pertarungan klasik di mana pemain dan lawan bergantian menyerang.
* **Input Pemain Interaktif:** Pemain (yang mengontrol "Naruto") dapat memilih aksi mereka.
* **Lawan CPU Otomatis:** Lawan ("Sasuke") akan otomatis menyerang balik setiap giliran.
* **Sistem HP & Damage:** Karakter memiliki atribut `hp` dan `damage` yang memengaruhi pertarungan.
* **Kondisi Kemenangan yang Jelas:** Pertarungan berakhir ketika HP salah satu karakter mencapai 0.

---

## 🛠️ Konsep Rust yang Dilatih

Proyek ini, meskipun sederhana, adalah latihan hebat untuk konsep-konsep fundamental Rust:

* **`struct`** dan **`impl`**: Mendefinisikan `Karakter` dan *method* bawaannya seperti `terima_damage`.
* **`Trait`**: Mengabstraksi perilaku dengan `trait BisaMenyerang` untuk *polymorphism*.
* **Ownership & Borrowing**: Menggunakan *mutable borrowing* (`&mut Karakter`) dengan aman untuk mengubah HP target.
* **Alur Kontrol**: Menggunakan `loop`, `if`, dan `break` untuk mengelola *game loop*.
* **`String` & `&str`**: Menangani nama karakter dan input pengguna.
* **Input/Output (I/O)**: Membaca input dari pengguna menggunakan `std::io::stdin`.
* **Tipe Data**: Memilih tipe data numerik yang tepat (`i16`) untuk statistik.

---

## 🎮 Cara Menjalankan

Anda hanya perlu Rust dan Cargo terinstal untuk menjalankan game ini.

1.  **Clone repositori ini:**
    ```bash
    git clone [https://github.com/achmadichzan/game-RPG-sederhana.git](https://github.com/achmadichzan/game-RPG-sederhana.git)
    ```

2.  **Masuk ke direktori proyek:**
    ```bash
    cd [NAMA_FOLDER_PROYEK_ANDA]
    ```

3.  **Jalankan program:**
    ```bash
    cargo run
    ```

---

## 🕹️ Cara Bermain

1.  Jalankan program menggunakan `cargo run`.
2.  Pertarungan akan dimulai secara otomatis.
3.  Saat giliran Anda (`Giliranmu, Naruto!`), ketik `1` lalu tekan `Enter` untuk menyerang.
4.  Jika Anda mengetik selain `1`, Anda akan melewatkan giliran.
5.  CPU (Sasuke) akan otomatis menyerang balik.
6.  Teruslah bermain sampai salah satu karakter menang!

## 🔮 Pengembangan Selanjutnya

Merasa tertantang? Berikut beberapa ide untuk mengembangkan proyek ini:

* **Aksi Lain:** Tambahkan opsi `(2) Sembuh` atau `(3) Bertahan`.
* **Elemen Acak:** Gunakan *crate* `rand` untuk membuat *damage* bervariasi (misal: antara 8-12).
* **Banyak Karakter:** Buat `struct` pemain dan CPU bisa memilih karakter dari daftar.
* **Sistem Pilihan:** Ganti `i16` untuk HP dan *damage* dengan `i32` agar angkanya bisa lebih besar.
