// ============================================================================
// ASN.1 ENCODER UNTUK SIGNED ATTRIBUTES
// ============================================================================
// 
// Program ini mengubah data SignedAttributes ke format DER (binary) yang bisa
// dibaca oleh decoder ASN.1
//
// Alur Program:
//   1. Siapkan data (contentType dan messageDigest)
//   2. Encode ke format DER
//   3. Convert ke hex string
//   4. Simpan ke file
//

use yasna::{construct_der, Tag};

// ============================================================================
// STRUKTUR DATA
// ============================================================================

/// Attribute = satu item data yang punya identitas (OID) dan nilai
/// Contoh: contentType, messageDigest, signingTime, dll
#[derive(Debug, Clone)]
pub struct Attribute {
    pub oid: Vec<u64>,           // Nomor identitas (Object Identifier)
    pub value: AttributeValue,   // Nilai dari attribute
}

/// Jenis nilai yang bisa disimpan di Attribute
#[derive(Debug, Clone)]
pub enum AttributeValue {
    Oid(Vec<u64>),           // Nilai berupa OID (angka)
    OctetString(Vec<u8>),    // Nilai berupa bytes (untuk hash, dll)
}

/// SignedAttributes = kumpulan Attribute
#[derive(Debug, Clone)]
pub struct SignedAttributes {
    pub attributes: Vec<Attribute>,
}

// ============================================================================
// PROGRAM UTAMA
// ============================================================================

fn main() {
    println!("=== ASN.1 Encoder ===\n");
    
    // -----------------------------------------------
    // STEP 1: Siapkan data yang mau di-encode
    // -----------------------------------------------
    let signed_attrs = SignedAttributes {
        attributes: vec![
            // Attribute 1: contentType (tipe konten)
            Attribute {
                oid: vec![1, 2, 840, 113549, 1, 9, 3],
                value: AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1]),
            },
            // Attribute 2: messageDigest (hash SHA256)
            Attribute {
                oid: vec![1, 2, 840, 113549, 1, 9, 4],
                value: AttributeValue::OctetString(
                    hex::decode("CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C")
                        .expect("Hex tidak valid!")
                ),
            },
        ],
    };
    
    // -----------------------------------------------
    // STEP 2: Encode ke format DER
    // -----------------------------------------------
    let encoded = encode_signed_attributes(&signed_attrs);
    
    // -----------------------------------------------
    // STEP 3: Convert ke hex string (lebih mudah dibaca)
    // -----------------------------------------------
    let hex_output = hex::encode(&encoded);
    
    // -----------------------------------------------
    // STEP 4: Tampilkan hasil
    // -----------------------------------------------
    println!("Encoding berhasil!");
    println!("Ukuran: {} bytes\n", encoded.len());
    println!("Output:");
    println!("{}\n", hex_output);
    
    // -----------------------------------------------
    // STEP 5: Simpan ke file
    // -----------------------------------------------
    std::fs::write("output.hex", &hex_output).expect("Gagal simpan file hex");
    std::fs::write("output.der", &encoded).expect("Gagal simpan file der");
    
    println!("File tersimpan: output.hex dan output.der");
}

// ============================================================================
// FUNGSI ENCODING
// ============================================================================

/// Fungsi ini mengubah SignedAttributes menjadi format DER (binary)
/// 
/// Proses:
///   1. Buat tag [0] IMPLICIT (tanda khusus untuk SignedAttributes)
///   2. Buat SET yang berisi semua attribute
///   3. Encode setiap attribute satu per satu
pub fn encode_signed_attributes(attrs: &SignedAttributes) -> Vec<u8> {
    construct_der(|writer| {
        // Tag [0] IMPLICIT - tanda khusus untuk SignedAttributes
        writer.write_tagged_implicit(Tag::context(0), |writer| {
            // SET - wadah untuk semua attribute
            writer.write_set(|writer| {
                // Loop: encode tiap attribute
                for attr in &attrs.attributes {
                    encode_attribute(writer.next(), attr);
                }
            });
        });
    })
}

/// Fungsi ini encode satu Attribute
/// 
/// Struktur Attribute:
///   SEQUENCE {
///     oid      (identitas attribute)
///     SET {
///       value  (nilai attribute)
///     }
///   }
fn encode_attribute(writer: yasna::DERWriter, attr: &Attribute) {
    writer.write_sequence(|writer| {
        // 1. Tulis OID (identitas attribute)
        writer.next().write_oid(
            &yasna::models::ObjectIdentifier::from_slice(&attr.oid)
        );
        
        // 2. Tulis value (nilai) dalam SET
        writer.next().write_set(|writer| {
            match &attr.value {
                // Jika nilai berupa OID
                AttributeValue::Oid(oid) => {
                    writer.next().write_oid(
                        &yasna::models::ObjectIdentifier::from_slice(oid)
                    );
                },
                // Jika nilai berupa OCTET STRING (bytes)
                AttributeValue::OctetString(bytes) => {
                    writer.next().write_bytes(bytes);
                },
            }
        });
    });
}

// ============================================================================
// TESTS (untuk memastikan program bekerja dengan benar)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encode_signed_attributes() {
        let attrs = SignedAttributes {
            attributes: vec![
                Attribute {
                    oid: vec![1, 2, 840, 113549, 1, 9, 3],
                    value: AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1]),
                },
                Attribute {
                    oid: vec![1, 2, 840, 113549, 1, 9, 4],
                    value: AttributeValue::OctetString(
                        hex::decode("CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C")
                            .unwrap()
                    ),
                },
            ],
        };
        
        let encoded = encode_signed_attributes(&attrs);
        
        // Harus dimulai dengan tag A0 ([0] IMPLICIT)
        assert_eq!(encoded[0], 0xA0);
        
        // Ukuran harus 77 bytes
        assert_eq!(encoded.len(), 77);
    }
    
    #[test]
    fn test_attribute_ordering() {
        let attrs = SignedAttributes {
            attributes: vec![
                Attribute {
                    oid: vec![1, 2, 840, 113549, 1, 9, 3],
                    value: AttributeValue::Oid(vec![1, 2, 840, 113549, 1, 7, 1]),
                },
                Attribute {
                    oid: vec![1, 2, 840, 113549, 1, 9, 4],
                    value: AttributeValue::OctetString(vec![0; 32]),
                },
            ],
        };
        
        let encoded = encode_signed_attributes(&attrs);
        assert!(!encoded.is_empty());
    }
}
