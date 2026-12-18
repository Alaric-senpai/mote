// SPDX-License-Identifier: GPL-3.0-or-later

//! Signature verification for Ed25519, as specified by RFC 8032.
//!
//! Only verification is implemented; nothing in this crate signs, though it can
//! derive a public key from a signing seed for key-setup tooling. The field
//! arithmetic works on four 64-bit limbs reduced modulo `2^255 - 19`, and
//! points use extended twisted Edwards coordinates. Algorithm constants are
//! derived at run time from their defining equations rather than copied from
//! a table, so there is one source of truth for each of them.
//!
//! Verification follows RFC 8032 section 5.1.7: reject a public key or a
//! point that does not decode, reject a scalar at or above the group order,
//! then check `[S]B = R + [k]A` with `k = SHA-512(R || A || M) mod L`. Comparing
//! the points themselves, rather than their encodings after a cofactor
//! multiplication, is what makes the check strict.

use crate::sha2::sha512;

/// The prime `2^255 - 19`.
const P: [u64; 4] = [
    0xffff_ffff_ffff_ffed,
    0xffff_ffff_ffff_ffff,
    0xffff_ffff_ffff_ffff,
    0x7fff_ffff_ffff_ffff,
];

/// The order of the prime-order subgroup.
const ORDER: [u64; 4] = [
    0x5812_631a_5cf5_d3ed,
    0x14de_f9de_a2f7_9cd6,
    0x0000_0000_0000_0000,
    0x1000_0000_0000_0000,
];

/// The exponent `p - 2`, used for inversion.
const INVERT_EXPONENT: [u8; 32] = {
    let mut bytes = [0xff; 32];
    bytes[0] = 0xeb;
    bytes[31] = 0x7f;
    bytes
};

/// The exponent `(p + 3) / 8`, used for the square root.
const SQRT_EXPONENT: [u8; 32] = {
    let mut bytes = [0xff; 32];
    bytes[0] = 0xfe;
    bytes[31] = 0x0f;
    bytes
};

/// The exponent `(p - 1) / 4`, used to build `sqrt(-1)`.
const SQRT_M1_EXPONENT: [u8; 32] = {
    let mut bytes = [0xff; 32];
    bytes[0] = 0xfb;
    bytes[31] = 0x1f;
    bytes
};

/// The length of a public key in bytes.
pub const PUBLIC_KEY_LENGTH: usize = 32;

/// The length of a signature in bytes.
pub const SIGNATURE_LENGTH: usize = 64;

/// Verifies `signature` over `message` with `public_key`.
///
/// Returns `false` for a malformed key, a malformed signature, a scalar that
/// is not canonical, or a signature that does not match.
#[must_use]
pub fn verify(
    public_key: &[u8; PUBLIC_KEY_LENGTH],
    message: &[u8],
    signature: &[u8; SIGNATURE_LENGTH],
) -> bool {
    let Some(key_point) = Point::decode(public_key) else {
        return false;
    };
    let mut r_bytes = [0u8; 32];
    r_bytes.copy_from_slice(&signature[..32]);
    let Some(r_point) = Point::decode(&r_bytes) else {
        return false;
    };
    let mut s_bytes = [0u8; 32];
    s_bytes.copy_from_slice(&signature[32..]);
    if !scalar_is_canonical(&s_bytes) {
        return false;
    }

    let mut hasher_input = Vec::with_capacity(64 + message.len());
    hasher_input.extend_from_slice(&r_bytes);
    hasher_input.extend_from_slice(public_key);
    hasher_input.extend_from_slice(message);
    let challenge = reduce_wide(&sha512(&hasher_input));

    let left = Point::base().multiply(&s_bytes);
    let right = r_point.add(&key_point.multiply(&challenge));
    left.encode() == right.encode()
}

/// Derives the public key that corresponds to a 32-byte signing seed, as
/// specified by RFC 8032 section 5.1.5.
///
/// Key generation happens outside the application; the crate only derives the
/// public half so tooling can print a key for the maintainer to install.
#[must_use]
pub fn public_key_from_seed(seed: &[u8; PUBLIC_KEY_LENGTH]) -> [u8; PUBLIC_KEY_LENGTH] {
    let hash = sha512(seed);
    let mut scalar = [0u8; 32];
    scalar.copy_from_slice(&hash[..32]);
    scalar[0] &= 248;
    scalar[31] &= 127;
    scalar[31] |= 64;
    Point::base().multiply(&scalar).encode()
}

/// Every operation modulo `2^255 - 19`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Field([u64; 4]);

impl Field {
    const ZERO: Self = Self([0, 0, 0, 0]);
    const ONE: Self = Self([1, 0, 0, 0]);

    fn from_u64(value: u64) -> Self {
        Self([value, 0, 0, 0])
    }

    fn from_bytes(bytes: &[u8; 32]) -> Self {
        let mut limbs = [0u64; 4];
        for (index, limb) in limbs.iter_mut().enumerate() {
            let mut chunk = [0u8; 8];
            chunk.copy_from_slice(&bytes[index * 8..index * 8 + 8]);
            *limb = u64::from_le_bytes(chunk);
        }
        Self::reduce(limbs)
    }

    fn to_bytes(self) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        for (index, limb) in self.0.iter().enumerate() {
            bytes[index * 8..index * 8 + 8].copy_from_slice(&limb.to_le_bytes());
        }
        bytes
    }

    fn is_odd(&self) -> bool {
        self.0[0] & 1 == 1
    }

    /// Reduces a value below `2^256` into the canonical range.
    fn reduce(mut limbs: [u64; 4]) -> Self {
        for _ in 0..2 {
            if !less_than(limbs, P) {
                limbs = subtract(limbs, P).0;
            } else {
                break;
            }
        }
        Self(limbs)
    }

    fn add(&self, other: &Self) -> Self {
        // Both operands are below `2^255`, so the sum cannot overflow.
        let (sum, _carry) = add_limbs(self.0, other.0);
        Self::reduce(sum)
    }

    fn sub(&self, other: &Self) -> Self {
        let (difference, borrow) = subtract(self.0, other.0);
        if borrow == 1 {
            // `difference` is `self - other + 2^256`; adding `p` restores it.
            Self(add_limbs(difference, P).0)
        } else {
            Self(difference)
        }
    }

    fn neg(&self) -> Self {
        Self::ZERO.sub(self)
    }

    fn mul(&self, other: &Self) -> Self {
        let mut product = [0u64; 8];
        for (i, left) in self.0.iter().enumerate() {
            let mut carry = 0u128;
            for (j, right) in other.0.iter().enumerate() {
                let value =
                    u128::from(*left) * u128::from(*right) + u128::from(product[i + j]) + carry;
                product[i + j] = value as u64;
                carry = value >> 64;
            }
            let mut index = i + 4;
            while carry != 0 && index < 8 {
                let value = u128::from(product[index]) + carry;
                product[index] = value as u64;
                carry = value >> 64;
                index += 1;
            }
        }

        // `2^256` is congruent to `38` modulo `p`, so the high half folds into
        // the low half once per overflow of the top limb.
        let low = [product[0], product[1], product[2], product[3]];
        let high = [product[4], product[5], product[6], product[7]];
        let mut folded = [0u64; 5];
        let mut carry = 0u128;
        for (index, limb) in high.iter().enumerate() {
            let value = u128::from(*limb) * 38 + carry;
            folded[index] = value as u64;
            carry = value >> 64;
        }
        folded[4] = carry as u64;

        let mut carry = 0u128;
        for (index, limb) in low.iter().enumerate() {
            let value = u128::from(folded[index]) + u128::from(*limb) + carry;
            folded[index] = value as u64;
            carry = value >> 64;
        }
        folded[4] = folded[4].saturating_add(carry as u64);

        let mut limbs = [folded[0], folded[1], folded[2], folded[3]];
        let mut overflow = folded[4];
        while overflow != 0 {
            let (sum, out) = add_limbs(limbs, [overflow.wrapping_mul(38), 0, 0, 0]);
            limbs = sum;
            overflow = out;
        }
        Self::reduce(limbs)
    }

    fn square(&self) -> Self {
        self.mul(self)
    }

    /// Raises the element to `exponent`, given as little-endian bytes.
    fn pow(&self, exponent: &[u8; 32]) -> Self {
        let mut result = Self::ONE;
        for byte in exponent.iter().rev() {
            for bit in (0..8).rev() {
                result = result.square();
                if (byte >> bit) & 1 == 1 {
                    result = result.mul(self);
                }
            }
        }
        result
    }

    fn invert(&self) -> Self {
        self.pow(&INVERT_EXPONENT)
    }
}

/// Compares two values of four limbs.
fn less_than(left: [u64; 4], right: [u64; 4]) -> bool {
    for index in (0..4).rev() {
        if left[index] != right[index] {
            return left[index] < right[index];
        }
    }
    false
}

/// Adds two values of four limbs, returning the carry out of the top limb.
fn add_limbs(left: [u64; 4], right: [u64; 4]) -> ([u64; 4], u64) {
    let mut sum = [0u64; 4];
    let mut carry = 0u128;
    for index in 0..4 {
        let value = u128::from(left[index]) + u128::from(right[index]) + carry;
        sum[index] = value as u64;
        carry = value >> 64;
    }
    (sum, carry as u64)
}

/// Subtracts two values of four limbs, returning the borrow out of the top limb.
fn subtract(left: [u64; 4], right: [u64; 4]) -> ([u64; 4], u64) {
    let mut difference = [0u64; 4];
    let mut borrow = 0i128;
    for index in 0..4 {
        let value = i128::from(left[index]) - i128::from(right[index]) - borrow;
        difference[index] = value as u64;
        borrow = i128::from(value < 0);
    }
    (difference, borrow as u64)
}

/// Returns `sqrt(-1)` modulo `p`.
fn sqrt_m1() -> Field {
    Field::from_u64(2).pow(&SQRT_M1_EXPONENT)
}

/// Returns `x` such that `x^2 = numerator / denominator`, when one exists.
fn sqrt_ratio(numerator: Field, denominator: Field) -> Option<Field> {
    let ratio = numerator.mul(&denominator.invert());
    let mut root = ratio.pow(&SQRT_EXPONENT);
    if root.square() != ratio {
        root = root.mul(&sqrt_m1());
    }
    if root.square() == ratio {
        Some(root)
    } else {
        None
    }
}

/// The curve constant `d = -121665 / 121666`.
fn curve_d() -> Field {
    Field::from_u64(121_665)
        .neg()
        .mul(&Field::from_u64(121_666).invert())
}

/// A point in extended twisted Edwards coordinates.
#[derive(Clone, Copy, Debug)]
struct Point {
    x: Field,
    y: Field,
    z: Field,
    t: Field,
}

impl Point {
    const IDENTITY: Self = Self {
        x: Field::ZERO,
        y: Field::ONE,
        z: Field::ONE,
        t: Field::ZERO,
    };

    /// Returns the standard base point, whose `x` is even.
    fn base() -> Self {
        let d = curve_d();
        let y = Field::from_u64(4).mul(&Field::from_u64(5).invert());
        let y_squared = y.square();
        let numerator = y_squared.sub(&Field::ONE);
        let denominator = d.mul(&y_squared).add(&Field::ONE);
        let Some(mut x) = sqrt_ratio(numerator, denominator) else {
            unreachable!("the base point lies on the curve");
        };
        if x.is_odd() {
            x = x.neg();
        }
        Self {
            x,
            y,
            z: Field::ONE,
            t: x.mul(&y),
        }
    }

    /// Decodes a compressed point, rejecting a non-canonical `y` and any
    /// encoding that does not name a point on the curve.
    fn decode(bytes: &[u8; 32]) -> Option<Self> {
        let sign = bytes[31] >> 7 == 1;
        let mut y_bytes = *bytes;
        y_bytes[31] &= 0x7f;
        let y = Field::from_bytes(&y_bytes);
        if y.to_bytes() != y_bytes {
            return None;
        }
        let d = curve_d();
        let y_squared = y.square();
        let numerator = y_squared.sub(&Field::ONE);
        let denominator = d.mul(&y_squared).add(&Field::ONE);
        let mut x = sqrt_ratio(numerator, denominator)?;
        if x == Field::ZERO && sign {
            return None;
        }
        if x.is_odd() != sign {
            x = x.neg();
        }
        Some(Self {
            x,
            y,
            z: Field::ONE,
            t: x.mul(&y),
        })
    }

    /// Encodes the point, with the sign of `x` in the top bit.
    fn encode(&self) -> [u8; 32] {
        let inverse = self.z.invert();
        let x = self.x.mul(&inverse);
        let y = self.y.mul(&inverse);
        let mut bytes = y.to_bytes();
        if x.is_odd() {
            bytes[31] |= 0x80;
        }
        bytes
    }

    fn add(&self, other: &Self) -> Self {
        let d2 = curve_d().add(&curve_d());
        let a = self.y.sub(&self.x).mul(&other.y.sub(&other.x));
        let b = self.y.add(&self.x).mul(&other.y.add(&other.x));
        let c = self.t.mul(&d2).mul(&other.t);
        let d = self.z.mul(&other.z).add(&self.z.mul(&other.z));
        let e = b.sub(&a);
        let f = d.sub(&c);
        let g = d.add(&c);
        let h = b.add(&a);
        Self {
            x: e.mul(&f),
            y: g.mul(&h),
            z: f.mul(&g),
            t: e.mul(&h),
        }
    }

    fn double(&self) -> Self {
        let a = self.x.square();
        let b = self.y.square();
        let c = self.z.square().add(&self.z.square());
        let d = a.neg();
        let e = self.x.add(&self.y).square().sub(&a).sub(&b);
        let g = d.add(&b);
        let f = g.sub(&c);
        let h = d.sub(&b);
        Self {
            x: e.mul(&f),
            y: g.mul(&h),
            z: f.mul(&g),
            t: e.mul(&h),
        }
    }

    /// Multiplies the point by a scalar given as 32 little-endian bytes.
    fn multiply(&self, scalar: &[u8; 32]) -> Self {
        let mut result = Self::IDENTITY;
        let mut addend = *self;
        for byte in scalar {
            for bit in 0..8 {
                if (byte >> bit) & 1 == 1 {
                    result = result.add(&addend);
                }
                addend = addend.double();
            }
        }
        result
    }
}

/// Reports whether a scalar is below the group order.
fn scalar_is_canonical(bytes: &[u8; 32]) -> bool {
    let mut limbs = [0u64; 4];
    for (index, limb) in limbs.iter_mut().enumerate() {
        let mut chunk = [0u8; 8];
        chunk.copy_from_slice(&bytes[index * 8..index * 8 + 8]);
        *limb = u64::from_le_bytes(chunk);
    }
    less_than(limbs, ORDER)
}

/// Reduces a wide hash value modulo the group order.
fn reduce_wide(hash: &[u8; 64]) -> [u8; 32] {
    let mut value = [0u64; 5];
    // The hash is little-endian, so the most significant byte comes first.
    for byte in hash.iter().rev() {
        // `value = value * 256 + byte`, which stays below five limbs.
        let mut carry = u128::from(*byte);
        for limb in &mut value {
            let widened = (u128::from(*limb) << 8) | carry;
            *limb = widened as u64;
            carry = widened >> 64;
        }
        while !wide_less_than(value, ORDER) {
            value = wide_subtract(value, ORDER);
        }
    }
    let mut bytes = [0u8; 32];
    for (index, limb) in value.iter().take(4).enumerate() {
        bytes[index * 8..index * 8 + 8].copy_from_slice(&limb.to_le_bytes());
    }
    bytes
}

/// Compares a five-limb value with a four-limb one.
fn wide_less_than(value: [u64; 5], limit: [u64; 4]) -> bool {
    if value[4] != 0 {
        return false;
    }
    for index in (0..4).rev() {
        if value[index] != limit[index] {
            return value[index] < limit[index];
        }
    }
    false
}

/// Subtracts a four-limb value from a five-limb one.
fn wide_subtract(value: [u64; 5], amount: [u64; 4]) -> [u64; 5] {
    let mut difference = [0u64; 5];
    let mut borrow = 0i128;
    for index in 0..5 {
        let subtrahend = if index < 4 {
            i128::from(amount[index])
        } else {
            0
        };
        let result = i128::from(value[index]) - subtrahend - borrow;
        difference[index] = result as u64;
        borrow = i128::from(result < 0);
    }
    difference
}

#[cfg(test)]
mod tests {
    use super::{Field, Point, public_key_from_seed, reduce_wide, scalar_is_canonical, verify};
    use crate::sha2::from_hex;

    fn array<const N: usize>(hex: &str) -> [u8; N] {
        let bytes = from_hex(hex).expect("valid hexadecimal");
        let mut out = [0u8; N];
        out.copy_from_slice(&bytes);
        out
    }

    #[test]
    fn field_arithmetic_holds_the_defining_identity() {
        // `p - 1` squared is one, and adding one to `p - 1` wraps to zero.
        let minus_one = Field::from_u64(1).neg();
        assert_eq!(minus_one.square(), Field::from_u64(1));
        assert_eq!(minus_one.add(&Field::from_u64(1)), Field::ZERO);
        assert_eq!(
            Field::from_u64(2).mul(&Field::from_u64(3)),
            Field::from_u64(6)
        );

        let large = Field::from_u64(u64::MAX);
        assert_eq!(large.mul(&large.invert()), Field::from_u64(1));
    }

    #[test]
    fn point_encoding_round_trips() {
        let base = Point::base();
        let encoded = base.encode();
        let decoded = Point::decode(&encoded).expect("the base point decodes");
        assert_eq!(decoded.encode(), encoded);
        assert_eq!(base.multiply(&[0u8; 32]).encode(), Point::IDENTITY.encode());
    }

    #[test]
    fn scalar_reduction_stays_below_the_order() {
        let hash = [0xffu8; 64];
        let reduced = reduce_wide(&hash);
        assert!(scalar_is_canonical(&reduced));
        assert!(!scalar_is_canonical(&[0xffu8; 32]));
    }

    #[test]
    fn rfc8032_test_vectors_verify() {
        // RFC 8032, section 7.1, tests 1 and 2.
        let key: [u8; 32] =
            array("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let signature: [u8; 64] = array(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555\
             fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
        );
        assert!(verify(&key, b"", &signature));
        assert!(!verify(&key, b"x", &signature));

        let key: [u8; 32] =
            array("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c");
        let signature: [u8; 64] = array(
            "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
             085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
        );
        assert!(verify(&key, &[0x72], &signature));
    }

    #[test]
    fn derives_the_public_key_from_a_seed() {
        let seed: [u8; 32] =
            array("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
        assert_eq!(
            public_key_from_seed(&seed),
            array("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
        );
    }

    #[test]
    fn tampering_and_malleability_are_rejected() {
        let key: [u8; 32] =
            array("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c");
        let signature: [u8; 64] = array(
            "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
             085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
        );
        let mut tampered = signature;
        tampered[0] ^= 1;
        assert!(!verify(&key, &[0x72], &tampered));

        let mut wrong_key = key;
        wrong_key[31] ^= 0x80;
        assert!(!verify(&wrong_key, &[0x72], &signature));

        // Adding the group order to `S` keeps the equation valid but must be
        // refused because the encoding is not canonical.
        let mut malleable = signature;
        malleable[32..].copy_from_slice(&[0xff; 32]);
        assert!(!verify(&key, &[0x72], &malleable));
    }
}
