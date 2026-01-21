# Penjelasan Code untuk Pemula

## 📖 Apa yang Dilakukan Program Ini?

Program ini mengubah data **SignedAttributes** (yang biasa ada di tanda tangan digital PDF) menjadi format **DER** yang bisa dibaca oleh decoder ASN.1.

## 🎯 Alur Program

```
1. Siapkan Data
   ↓
2. Encode ke DER (binary)
   ↓
3. Convert ke Hex String
   ↓
4. Tampilkan & Simpan
```

## 📝 Penjelasan Code Step-by-Step

### 1️⃣ Struktur Data

```rust
pub struct Attribute {
    pub oid: Vec<u64>,           // Nomor identitas
    pub value: AttributeValue,   // Nilai
}
```

**Penjelasan:**
- `Attribute` = satu item data (seperti contentType atau messageDigest)
- `oid` = nomor identitas (seperti 1.2.840.113549.1.9.3)
- `value` = nilai dari attribute (bisa OID atau bytes)

---

### 2️⃣ Jenis Nilai

```rust
pub enum AttributeValue {
    Oid(Vec<u64>),           // Untuk nilai berupa angka
    OctetString(Vec<u8>),    // Untuk nilai berupa bytes/hex
}
```

**Penjelasan:**
- `Oid` = dipakai untuk nilai yang berupa nomor identitas
- `OctetString` = dipakai untuk nilai yang berupa hex/bytes (seperti hash SHA256)

---

### 3️⃣ Fungsi Main

```rust
fn main() {
    // STEP 1: Siapkan data
    let signed_attrs = SignedAttributes {
        attributes: vec![
            Attribute {
                oid: vec![1, 2, 840, 113549, 1, 9, 3],
                value: AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1]),
            },
            // ... attribute lainnya
        ],
    };
    
    // STEP 2: Encode
    let encoded = encode_signed_attributes(&signed_attrs);
    
    // STEP 3: Convert ke hex
    let hex_output = hex::encode(&encoded);
    
    // STEP 4: Simpan
    std::fs::write("output.hex", &hex_output);
}
```

**Penjelasan:**
1. **Buat data** - Isi vector dengan attribute yang mau di-encode
2. **Encode** - Panggil fungsi `encode_signed_attributes()` untuk ubah jadi DER
3. **Convert** - Ubah binary DER jadi hex string (lebih mudah dibaca manusia)
4. **Simpan** - Tulis hasil ke file `output.hex` dan `output.der`

---

### 4️⃣ Fungsi Encoding

```rust
pub fn encode_signed_attributes(attrs: &SignedAttributes) -> Vec<u8> {
    construct_der(|writer| {
        writer.write_tagged_implicit(Tag::context(0), |writer| {
            writer.write_set(|writer| {
                for attr in &attrs.attributes {
                    encode_attribute(writer.next(), attr);
                }
            });
        });
    })
}
```

**Penjelasan:**
1. `construct_der()` - Fungsi dari library yasna untuk membuat DER
2. `write_tagged_implicit()` - Buat tag [0] IMPLICIT (tanda khusus SignedAttributes)
3. `write_set()` - Buat wadah untuk semua attribute
4. Loop `for` - Encode setiap attribute satu per satu

---

### 5️⃣ Encode Satu Attribute

```rust
fn encode_attribute(writer: yasna::DERWriter, attr: &Attribute) {
    writer.write_sequence(|writer| {
        // 1. Tulis OID
        writer.next().write_oid(&yasna::models::ObjectIdentifier::from_slice(&attr.oid));
        
        // 2. Tulis value
        writer.next().write_set(|writer| {
            match &attr.value {
                AttributeValue::Oid(oid) => {
                    writer.next().write_oid(&yasna::models::ObjectIdentifier::from_slice(oid));
                },
                AttributeValue::OctetString(bytes) => {
                    writer.next().write_bytes(bytes);
                },
            }
        });
    });
}
```

**Penjelasan:**
1. `write_sequence()` - Setiap attribute dibungkus dalam SEQUENCE
2. Tulis OID (identitas attribute)
3. Tulis value:
   - Jika value berupa OID → pakai `write_oid()`
   - Jika value berupa bytes → pakai `write_bytes()`

---

## 🔧 Cara Ganti Data

### Ganti Hash (Message Digest)

Cari di `main()`:
```rust
hex::decode("CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C")
```

Ganti dengan hash Anda:
```rust
hex::decode("YOUR_HEX_HERE")
```

### Tambah Attribute Baru

Tambah di vector `attributes`:
```rust
Attribute {
    oid: vec![1, 2, 840, 113549, 1, 9, 5],  // signingTime
    value: AttributeValue::OctetString(b"260112025233Z".to_vec()),
},
```

---

## 📊 Output Program

```
=== ASN.1 Encoder ===

✅ Encoding berhasil!
📊 Ukuran: 77 bytes

📝 Output:
a04b301806092a864886f70d010903310b06092a864886f70d010701302f...

💾 File tersimpan: output.hex dan output.der
```

---

## 🎓 Istilah Penting

| Istilah | Artinya |
|---------|---------|
| **ASN.1** | Format standar untuk encode data terstruktur |
| **DER** | Binary format dari ASN.1 (seperti .exe tapi untuk data) |
| **OID** | Object Identifier - nomor identitas unik (seperti 1.2.840.113549.1.9.3) |
| **SEQUENCE** | Urutan data (seperti array yang berurutan) |
| **SET** | Kumpulan data (seperti array tapi bisa acak) |
| **OCTET STRING** | Data mentah dalam bentuk bytes |
| **IMPLICIT** | Tag yang tidak double-encode (lebih efisien) |

---

## ✅ Checklist Pemahaman

- [ ] Saya paham `Attribute` itu apa
- [ ] Saya paham perbedaan `Oid` dan `OctetString`
- [ ] Saya bisa ganti hash di code
- [ ] Saya bisa tambah attribute baru
- [ ] Saya paham output hex itu hasil encoding DER
- [ ] Saya bisa run program dengan `cargo run`

---

## 🚀 Next Steps

1. **Coba ganti data** - Edit hash atau tambah attribute baru
2. **Run program** - `cargo run` untuk lihat hasilnya
3. **Verify** - Paste hex output ke https://lapo.it/asn1js/
4. **Experiment** - Coba kombinasi attribute yang berbeda

---

**Jika ada yang kurang jelas, tanya aja! 😊**
