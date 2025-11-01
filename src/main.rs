struct Karakter {
    nama: String,
    hp: i16,
    damage: i16
}

impl Karakter {
    fn terima_damage(&mut self, damage: i16) {
        self.hp -= damage;

        if self.hp < 0 {
            self.hp = 0;
        }
    }
}

trait BisaMenyerang {
    fn serang(&self, target: &mut Karakter);
}

impl BisaMenyerang for Karakter {
    fn serang(&self, target: &mut Karakter) {
        target.terima_damage(self.damage);
    }
}

fn main() {
    let mut naruto = Karakter {
        nama: "Naruto".to_string(),
        hp: 100,
        damage: 10
    };

    let mut sasuke = Karakter {
        nama: "Sasuke".to_string(),
        hp: 90,
        damage: 12
    };

    println!("{} ({} HP, {} Damage) vs {} ({} HP, {} Damage)",
             naruto.nama, naruto.hp, naruto.damage, sasuke.nama, sasuke.hp, sasuke.damage);
    println!("PERTARUNGAN DIMULAI!");

    loop {
        println!("\nGiliranmu, Naruto!");
        println!("Pilih aksi: (1) Serang");

        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Gagal membaca input");

        if input.trim() == "1" {
            println!("Naruto menyerang...");
            naruto.serang(&mut sasuke);
            println!("HP Sasuke sekarang: {}", sasuke.hp);
        } else {
            println!("Naruto tidak melakukan apa-apa!");
        }

        if sasuke.hp == 0 {
            println!("\n{} menang!", naruto.nama);
            break;
        }

        println!("\nSasuke Menyerang...");
        sasuke.serang(&mut naruto);
        print!("HP Naruto sekarang: {}\n", naruto.hp);

        if naruto.hp == 0 {
            println!("\n{} menang!", sasuke.nama);
            break;
        }
    }
}