# Quick Start Guide - ASN.1 SignedAttributes Encoder

## 🚀 Cara Cepat

### 1. Build & Run
```bash
cargo run
```

### 2. Output
```
✅ Encoded DER (hex):
a04b301806092a864886f70d010903310b06092a864886f70d010701302f06092a864886f70d01090431220420cb1c8dc0fb0710dc0b17ef2a3b9355e98496fecce6dc74d17b552f89bc06000c

📏 Length: 77 bytes
💾 Saved: output.hex, output.der
```

## 📝 Modifikasi Data

Edit `src/main.rs`:

```rust
let signed_attrs = SignedAttributes {
    attributes: vec![
        // Attribute 1: contentType
        Attribute {
            oid: vec![1, 2, 840, 113549, 1, 9, 3],
            value: AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1]),
        },
        // Attribute 2: messageDigest
        Attribute {
            oid: vec![1, 2, 840, 113549, 1, 9, 4],
            value: AttributeValue::OctetString(
                hex::decode("YOUR_HEX_DATA_HERE").expect("Invalid hex")
            ),
        },
    ],
};
```

## 🔍 Verify

### Online
Paste hex ke: https://lapo.it/asn1js/

### Java
```bash
javac Asn1Decoder.java
java Asn1Decoder output.hex
```

Expected output:
```
✅ SignedAttributes [0] IMPLICIT
   Length: 75 bytes

Attribute 1:
  Type: 1.2.840.113549.1.9.3 (contentType - PKCS #9)
  Value: 1.2.840.113549.1.7.1 (data - PKCS #7)

Attribute 2:
  Type: 1.2.840.113549.1.9.4 (messageDigest - PKCS #9)
  Value (OCTET STRING): CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C
```

## 📦 Struktur Data

```rust
// Untuk OID value
AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1])

// Untuk OCTET STRING
AttributeValue::OctetString(hex::decode("CB1C8DC0...").unwrap())

// Untuk INTEGER (jika perlu extend)
// AttributeValue::Integer(123)
```

## 🎯 Contoh Lengkap

### Input dari PDF Decoder
```
SignedAttributes [0] (3 elem)
  Attribute 1: contentType = 1.2.840.113549.1.7.1
  Attribute 2: messageDigest = CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C
  Attribute 3: signingTime = 260112025233Z
```

### Implementasi
```rust
let signed_attrs = SignedAttributes {
    attributes: vec![
        Attribute {
            oid: vec![1, 2, 840, 113549, 1, 9, 3],
            value: AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1]),
        },
        Attribute {
            oid: vec![1, 2, 840, 113549, 1, 9, 4],
            value: AttributeValue::OctetString(
                hex::decode("CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C")
                    .expect("Invalid hex")
            ),
        },
        Attribute {
            oid: vec![1, 2, 840, 113549, 1, 9, 5],
            value: AttributeValue::OctetString(b"260112025233Z".to_vec()),
        },
    ],
};
```

## ✅ Testing

```bash
# Run tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_encode_signed_attributes
```

## 🔧 Troubleshooting

| Error | Solution |
|-------|----------|
| `Invalid hex string` | Check hex format (harus genap, valid chars) |
| `Type mismatch u32/u64` | OID harus `Vec<u64>` |
| `Tag mismatch` | Verify IMPLICIT vs EXPLICIT |

## 📱 Common OIDs

```rust
// PKCS #9 Attributes
vec![1, 2, 840, 113549, 1, 9, 3]  // contentType
vec![1, 2, 840, 113549, 1, 9, 4]  // messageDigest
vec![1, 2, 840, 113549, 1, 9, 5]  // signingTime

// PKCS #7 Content Types
vec![1, 2, 840, 113549, 1, 7, 1]  // data
vec![1, 2, 840, 113549, 1, 7, 2]  // signedData

// Hash Algorithms
vec![2, 16, 840, 1, 101, 3, 4, 2, 1]  // SHA256
```

---

**That's it! Simple, structured, dan mudah di-customize.** 🎉
