use super::*;

fn generated() -> (Vec<u8>, Vec<u8>) {
    let output = generate_with_entropy(|bytes| {
        bytes.fill(0);
        bytes[31] = 1;
        Ok(())
    })
    .unwrap();
    match output {
        Output::Pair(private, public) => (private, public),
        _ => panic!("generation must return a pair"),
    }
}

#[test]
fn generated_keys_export_import_sign_and_reject_changes() {
    let (private, public) = generated();
    assert!(matches!(import_private(&private), Ok(Output::Bytes(data)) if data == private));
    assert!(matches!(import_public(&public), Ok(Output::Bytes(data)) if data == public));
    assert!(matches!(derive_public(&private), Ok(Output::Bytes(data)) if data == public));
    let Output::Bytes(signature) = sign(b"message", &private).unwrap() else {
        panic!("signing must return DER bytes");
    };
    assert!(matches!(
        verify(b"message", &public, &signature),
        Ok(Output::Verified(true))
    ));
    assert!(matches!(
        verify(b"changed", &public, &signature),
        Ok(Output::Verified(false))
    ));
    assert!(matches!(
        verify(b"message", &public, &[1, 2, 3]),
        Ok(Output::Verified(false))
    ));
}

#[test]
fn malformed_keys_and_unknown_operations_are_errors() {
    assert!(import_private(&[1, 2, 3]).is_err());
    assert!(import_public(&[1, 2, 3]).is_err());
    assert!(derive_public(&[1, 2, 3]).is_err());
    assert!(sign(b"message", &[1, 2, 3]).is_err());
    assert!(verify(b"message", &[1, 2, 3], &[1, 2, 3]).is_err());
    assert!(operation("unsupported", &[vec![], vec![], vec![]]).is_err());
}

#[test]
fn entropy_failures_propagate_and_invalid_scalars_are_retried() {
    let failure = generate_with_entropy(|_| Err("OS entropy unavailable".into()));
    assert!(matches!(failure, Err(message) if message == "OS entropy unavailable"));
    let mut attempts = 0;
    let generated = generate_with_entropy(|bytes| {
        attempts += 1;
        bytes.fill(0);
        if attempts > 1 {
            bytes[31] = 1;
        }
        Ok(())
    });
    assert!(generated.is_ok());
    assert_eq!(attempts, 2);
}

#[test]
fn a_valid_entropy_scalar_produces_the_corresponding_public_key() {
    let generated = generate_with_entropy(|bytes| {
        bytes.fill(0);
        bytes[31] = 1;
        Ok(())
    })
    .unwrap();
    let Output::Pair(private, public) = generated else {
        panic!("expected an actual key pair");
    };
    assert!(matches!(derive_public(&private), Ok(Output::Bytes(derived)) if derived==public));
}

#[test]
fn entropy_failure_after_rejected_scalar_never_returns_a_fabricated_key() {
    let mut attempts = 0;
    let result = generate_with_entropy(|bytes| {
        attempts += 1;
        if attempts == 1 {
            bytes.fill(0);
            return Ok(());
        }
        Err("entropy source failed during rejection sampling".into())
    });
    assert!(
        matches!(result, Err(message) if message == "entropy source failed during rejection sampling")
    );
    assert_eq!(attempts, 2);
}

#[test]
fn zero_and_out_of_range_scalars_are_rejected_before_key_serialization() {
    let mut attempts = 0;
    let generated = generate_with_entropy(|bytes| {
        attempts += 1;
        match attempts {
            1 => bytes.fill(0),
            2 => bytes.fill(255),
            _ => {
                bytes.fill(0);
                bytes[31] = 1;
            }
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(attempts, 3);
    let Output::Pair(private, public) = generated else {
        panic!("expected real key pair");
    };
    let secret = SecretKey::from_pkcs8_der(&private).unwrap();
    assert_eq!(secret.to_bytes()[31], 1);
    assert_eq!(public_der(&secret.public_key()).unwrap(), public);
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap())
        .collect()
}

fn scalar_pair(scalar: u8) -> (Vec<u8>, Vec<u8>) {
    let mut bytes = [0u8; 32];
    bytes[31] = scalar;
    let key = SecretKey::from_slice(&bytes).unwrap();
    (
        private_der(&key).unwrap(),
        public_der(&key.public_key()).unwrap(),
    )
}

fn bytes_of(output: Result<Output, String>) -> Vec<u8> {
    match output.unwrap() {
        Output::Bytes(data) => data,
        _ => panic!("expected bytes"),
    }
}

#[test]
fn ed25519_matches_the_rfc_8032_vectors() {
    let seed = hex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let public = bytes_of(ed_public(&seed));
    assert_eq!(
        public,
        hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
    );
    let signature = bytes_of(ed_sign(b"", &seed));
    assert_eq!(signature, hex("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"));
    assert!(matches!(
        ed_verify(b"", &public, &signature),
        Ok(Output::Verified(true))
    ));
    assert!(matches!(
        ed_verify(b"x", &public, &signature),
        Ok(Output::Verified(false))
    ));
    assert!(matches!(
        ed_verify(b"", &public, &[1]),
        Ok(Output::Verified(false))
    ));
    assert!(ed_public(&[1, 2, 3]).is_err());
    assert!(ed_sign(b"", &[1, 2, 3]).is_err());
}

#[test]
fn p1363_signatures_are_raw_and_verify_only_unchanged_data() {
    let (private, public) = scalar_pair(7);
    let signature = bytes_of(sign_p1363(b"message", &private));
    assert_eq!(signature.len(), 64);
    assert!(matches!(
        verify_p1363(b"message", &public, &signature),
        Ok(Output::Verified(true))
    ));
    assert!(matches!(
        verify_p1363(b"other", &public, &signature),
        Ok(Output::Verified(false))
    ));
    assert!(matches!(
        verify_p1363(b"message", &public, &[1, 2]),
        Ok(Output::Verified(false))
    ));
    assert!(sign_p1363(b"message", &[1]).is_err());
    assert!(verify_p1363(b"message", &[1], &signature).is_err());
}

#[test]
fn ecdh_returns_the_shared_x_coordinate_in_both_directions() {
    let (private_one, public_one) = scalar_pair(1);
    let (private_two, public_two) = scalar_pair(2);
    let forward = bytes_of(ecdh(&private_one, &public_two));
    assert_eq!(forward, bytes_of(ecdh(&private_two, &public_one)));
    assert_eq!(
        forward,
        hex("7cf27b188d034f7e8a52380304b51ac3c08969e277f21b35a60b48fc47669978")
    );
    assert!(ecdh(&[1], &public_two).is_err());
    assert!(ecdh(&private_one, &[1]).is_err());
}

#[test]
fn new_operations_dispatch_by_name() {
    let (private, public) = scalar_pair(3);
    let inputs = [b"data".to_vec(), private.clone(), vec![]];
    let Ok(Output::Bytes(signature)) = operation("sign-p1363", &inputs) else {
        panic!("p1363 signing must return bytes");
    };
    let verify_inputs = [b"data".to_vec(), public.clone(), signature];
    assert!(matches!(
        operation("verify-p1363", &verify_inputs),
        Ok(Output::Verified(true))
    ));
    assert!(matches!(
        operation("ecdh", &[private, public, vec![]]),
        Ok(Output::Bytes(_))
    ));
    let seed = vec![5u8; 32];
    let Ok(Output::Bytes(key)) = operation("ed-public", &[seed.clone(), vec![], vec![]]) else {
        panic!("ed-public must return bytes");
    };
    let Ok(Output::Bytes(signature)) = operation("ed-sign", &[b"d".to_vec(), seed, vec![]]) else {
        panic!("ed-sign must return bytes");
    };
    assert!(matches!(
        operation("ed-verify", &[b"d".to_vec(), key, signature]),
        Ok(Output::Verified(true))
    ));
}

#[test]
fn x25519_matches_the_rfc_7748_vectors() {
    let alice = hex("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let bob = hex("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
    let bob_public = bytes_of(x_public(&bob));
    assert_eq!(
        bob_public,
        hex("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f")
    );
    let shared = bytes_of(x_agree(&alice, &bob_public));
    assert_eq!(
        shared,
        hex("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742")
    );
    let low_order = bytes_of(x_agree(&alice, &[0u8; 32]));
    assert!(low_order.iter().all(|byte| *byte == 0));
    assert!(x_public(&[1, 2]).is_err());
    assert!(x_agree(&alice, &[1]).is_err());
    assert!(matches!(
        operation("x-public", &[alice.clone(), vec![], vec![]]),
        Ok(Output::Bytes(_))
    ));
    assert!(matches!(
        operation("x-agree", &[alice, bob_public, vec![]]),
        Ok(Output::Bytes(_))
    ));
}
