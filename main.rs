use std::io;
fn main(){
    println!("=Kütüphane Yönetim sistemi=");

    println!("Kullanıcı Adı:");
    let mut kullanici=String::new();
    io::stdin()
    .read_line(&mut kullanici)
    .expect("Failed to read line");
println!("Şifre :");
let mut sifre = String::new();
io::stdin()
    .read_line(&mut sifre)
    .expect("Failed to read line");
if kullanici.trim() == "ogrenci" && sifre.trim() =="1234"{
    println!("Giriş başarılı!");
    loop {
        println!("\n1- Kitapları Görüntüle");
        println!("2- Çıkış");
        println!("Seçiminiz :");
        let mut secim = String::new();
        io::stdin()
    .read_line(&mut secim)
    .expect("Failed to read line");
match secim.trim() {
    "1" => {
        println!("Henüz kitap eklenmedi");
    }
    "2" => {
        println!("Program Kapatıldı.");
        break;
    }
    _ => {
        println!("Geçersiz seçim");
    }
}
    }
}
else {
    println!("Hatalı kullanıcı adı veya şifre!");
}
}