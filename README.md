# ASN.1 Encoder - Reverse Engineering Tool

Project Rust sederhana untuk encoding data ASN.1 SignedAttributes (PKCS#7/CMS) ke format DER/hex menggunakan library `yasna`.

## 📋 Deskripsi

Tool ini memungkinkan Anda untuk:
- Input data SignedAttributes dalam format terstruktur
- Encode ke DER binary format
- Output sebagai hex string dan binary DER file
- Kompatibel dengan Java decoder dan ASN.1 online tools

## 🔧 Requirements

- Rust (edisi 2021 atau lebih baru)
- Cargo (package manager Rust)

## 📦 Dependencies

```toml
yasna = "0.5"    # Library untuk ASN.1 DER encoding
hex = "0.4"      # Konversi binary ke hex
chrono = "0.4"   # Handling timestamp
```

## 🚀 Instalasi dan Penggunaan

### 1. Clone atau Download Project

```bash
cd reverse
```

### 2. Build Project

```bash
cargo build --release
```

### 3. Run Encoder

```bash
cargo run
```

Output akan ditampilkan di terminal dan disimpan ke file `output.hex`

## 📝 Struktur Project

```
reverse/
├── .github/
│   └── copilot-instructions.md  # Instruksi project
├── src/
│   └── main.rs                  # Implementasi encoder
├── Cargo.toml                   # Dependencies dan konfigurasi
├── README.md                    # Dokumentasi ini
└── output.hex                   # Output hasil encoding (generated)
```

## 🔍 Cara Kerja

### 1. **Struktur PKCS#7 SignedData**

Tool ini meng-encode struktur PKCS#7 yang terdiri dari:

```
ContentInfo
├── contentType: signedData (OID: 1.2.840.113549.1.7.2)
└── content [0] EXPLICIT
    └── SignedData
        ├── version: 1
        ├── digestAlgorithms: SHA256
        ├── encapContentInfo: data (OID: 1.2.840.113549.1.7.1)
        ├── certificates [0] IMPLICIT
        │   ├── Root CA Certificate
        │   ├── Intermediate CA Certificate
        │   └── End Entity Certificate
        └── signerInfos
            └── SignerInfo
                ├── version: 1
                ├── issuerAndSerialNumber
                ├── digestAlgorithm: SHA256
                ├── signedAttrs [0] IMPLICIT
                │   ├── contentType
                │   ├── messageDigest
                │   └── signingTime
                ├── signatureAlgorithm: sha256WithRSAEncryption
                └── signature (256 bytes)
```

### 2. **Modifikasi Data**

Untuk menggunakan data Anda sendiri, edit fungsi-fungsi di `src/main.rs`:

#### A. Mengubah Certificate Data

Edit fungsi `encode_certificate_tbs()`:

```rust
// Ubah serial number
writer.next().write_bytes(&[0x11, 0x79, 0x97, 0xf2, 0xa0, 0xa2, 0xe9, 0xdf]);

// Ubah waktu validitas
writer.next().write_sequence(|writer| {
    writer.next().write_utf8_string("20251218030038Z");  // notBefore
    writer.next().write_utf8_string("20271218030037Z");  // notAfter
});
```

#### B. Mengubah Public Key

Ganti placeholder dengan public key asli:

```rust
// Ubah dari:
let pubkey_placeholder = vec![0u8; 270];

// Ke:
let pubkey_hex = "308201..."; // Hex string public key Anda
let pubkey_bytes = hex::decode(pubkey_hex).unwrap();
writer.next().write_bytes(&pubkey_bytes);
```

#### C. Mengubah Signature

Ganti placeholder dengan signature asli:

```rust
// Di fungsi encode_signer_info()
let signature_hex = "adcd20..."; // Hex string signature Anda
let signature_bytes = hex::decode(signature_hex).unwrap();
writer.next().write_bytes(&signature_bytes);
```

#### D. Mengubah Message Digest

Edit di bagian signedAttrs:

```rust
// messageDigest
writer.next().write_sequence(|writer| {
    writer.next().write_oid(&yasna::models::ObjectIdentifier::from_slice(&[1, 2, 840, 113549, 1, 9, 4]));
    writer.next().write_set(|writer| {
        let digest_hex = "cb1c8d..."; // SHA256 hash Anda
        let digest_bytes = hex::decode(digest_hex).unwrap();
        writer.next().write_bytes(&digest_bytes);
    });
});
```

### 3. **Workflow Lengkap**

```
1. Data ter-decode dari PDF
   ↓
2. Identifikasi struktur ASN.1
   ↓
3. Edit src/main.rs dengan data asli
   ↓
4. cargo run
   ↓
5. Output hex di terminal & output.hex
   ↓
6. Verify dengan ASN.1 decoder
```

## 🎯 Contoh Penggunaan

### Scenario: Membuat Signature Baru

1. **Extract data dari decoder**
   - Dapatkan certificate (hex)
   - Dapatkan public key (hex)
   - Dapatkan signature (hex)
   - Dapatkan message digest (hex)

2. **Edit `main.rs`**
   ```rust
   // Tambahkan fungsi helper untuk menggunakan data asli
   fn get_certificate_bytes() -> Vec<u8> {
       let cert_hex = "308205a5..."; // Dari decoder
       hex::decode(cert_hex).unwrap()
   }
   ```

3. **Run dan verify**
   ```bash
   cargo run
   # Check output.hex
   # Verify dengan ASN.1 online decoder
   ```

## 🛠️ Tips & Tricks

### 1. Debug ASN.1 Structure

Tambahkan logging untuk debug:

```rust
println!("Certificate size: {} bytes", cert_bytes.len());
println!("Signature size: {} bytes", sig_bytes.len());
```

Gunakan ASN.1 online decoder:
- https://lapo.it/asn1js/
- https://holtstrom.com/michael/tools/asn1decoder.php

Copy output hex dan paste untuk verify struktur

### 3. Handling Large Data

Untuk data besar, gunakan file:

```rust
use std::fs;

fn main() {
    let cert_data = fs::read("input_cert.der").unwrap();
    // Process...
}
```
- [yasna Documentation](https://docs.rs/yasna/)
- [ASN.1 Complete Guide](https://letsencrypt.org/docs/a-warm-welcome-to-asn1-and-der/)
- [X.509 Certificate Format](https://www.rfc-editor.org/rfc/rfc5280)

## ⚠️ Catatan Penting

1. **Placeholder Data**: Code ini menggunakan placeholder (null bytes) untuk:
   - Public keys (270 bytes)
   - Signatures (256 bytes)
   - Message digests (32 bytes SHA256)

2. **Customize**: Ganti semua placeholder dengan data asli Anda

3. **Security**: Jangan commit private keys atau data sensitif ke repository

4. **Testing**: Selalu verify output dengan ASN.1 decoder sebelum digunakan


### Error: "could not find BitVec"

### Error: "mismatched types DERWriter"

### Warning: "unused function"
- Check struktur ASN.1 tag numbers
- Verify IMPLICIT vs EXPLICIT tagging
- Validate OID sequences

## 📄 License

MIT License - Feel free to use and modify

## 👤 Author

Project untuk reverse engineering ASN.1 encoding dari PDF digital signatures
## 🔄 Updates
- **v0.1.0** (2026-01-21): Initial release dengan PKCS#7 SignedData encoding

---

**Happy Encoding! 🚀**

Jika ada pertanyaan atau issue, silakan buka issue di repository ini.
