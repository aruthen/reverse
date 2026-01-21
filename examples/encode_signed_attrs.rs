use yasna::{construct_der, Tag};

fn main() {
    // Encode SignedAttributes dari PDF
    let encoded = encode_signed_attributes();
    
    // Convert ke hex
    let hex_output = hex::encode(&encoded);
    
    println!("SignedAttributes Encoded (hex):");
    println!("{}", hex_output);
    println!("\nLength: {} bytes", encoded.len());
    
    // Save to file
    std::fs::write("signed_attrs_output.hex", &hex_output).expect("Unable to write file");
    println!("\nOutput saved to signed_attrs_output.hex");
}

fn encode_signed_attributes() -> Vec<u8> {
    construct_der(|writer| {
        // SignedAttributes [0] IMPLICIT
        // Ini adalah SET of Attribute, bukan SEQUENCE
        writer.write_tagged_implicit(Tag::context(0), |writer| {
            writer.write_set(|writer| {
                // Attribute 1: contentType
                writer.next().write_sequence(|writer| {
                    // type: contentType OID (1.2.840.113549.1.9.3)
                    writer.next().write_oid(
                        &yasna::models::ObjectIdentifier::from_slice(&[1, 2, 840, 113549, 1, 9, 3])
                    );
                    
                    // values: SET
                    writer.next().write_set(|writer| {
                        // AttributeValue: data OID (1.2.840.113549.1.7.1)
                        writer.next().write_oid(
                            &yasna::models::ObjectIdentifier::from_slice(&[1, 2, 840, 113549, 1, 7, 1])
                        );
                    });
                });
                
                // Attribute 2: messageDigest
                writer.next().write_sequence(|writer| {
                    // type: messageDigest OID (1.2.840.113549.1.9.4)
                    writer.next().write_oid(
                        &yasna::models::ObjectIdentifier::from_slice(&[1, 2, 840, 113549, 1, 9, 4])
                    );
                    
                    // values: SET
                    writer.next().write_set(|writer| {
                        // AttributeValue: OCTET STRING dengan message digest
                        let digest_hex = "CB1C8DC0FB0710DC0B17EF2A3B9355E98496FECCE6DC74D17B552F89BC06000C";
                        let digest_bytes = hex::decode(digest_hex).expect("Invalid digest hex");
                        writer.next().write_bytes(&digest_bytes);
                    });
                });
            });
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_signed_attrs_encoding() {
        let encoded = encode_signed_attributes();
        assert!(!encoded.is_empty());
        
        // SignedAttributes should start with A0 (context tag 0 implicit)
        assert_eq!(encoded[0], 0xA0);
        
        println!("Encoded: {}", hex::encode(&encoded));
    }
}
