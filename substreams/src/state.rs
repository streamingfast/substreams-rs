use crate::scalar::{BigDecimal, BigInt};
#[cfg(target_arch = "wasm32")]
use crate::{externs, memory};

#[cfg(target_arch = "wasm32")]
pub fn foundational_store_get(store_index: u32, req_ptr: u32, req_len: u32) -> u64 {
    unsafe { externs::state::foundational_store_get_entries(store_index, req_ptr, req_len) }
}

#[cfg(target_arch = "wasm32")]
pub fn foundational_store_get_first(store_index: u32, req_ptr: u32, req_len: u32) -> u64 {
    unsafe { externs::state::foundational_store_get_first_entries(store_index, req_ptr, req_len) }
}

// noop
#[cfg(not(target_arch = "wasm32"))]
pub fn foundational_store_get(_: u32, _: u32, _: u32) -> u64 {
    0
}
#[cfg(not(target_arch = "wasm32"))]
pub fn foundational_store_get_first(_: u32, _: u32, _: u32) -> u64 {
    0
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn get_at<K: AsRef<str>>(store_idx: u32, ord: i64, key: K) -> Option<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe {
            let key_bytes = key.as_bytes();
            let output_ptr = memory::alloc(8);
            let found = externs::state::get_at(
                store_idx,
                ord,
                key_bytes.as_ptr(),
                key_bytes.len() as u32,
                output_ptr as u32,
            );
            return if found == 1 {
                Some(memory::get_output_data(output_ptr))
            } else {
                None
            };
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    None
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn has_at<K: AsRef<str>>(store_idx: u32, ord: i64, key: K) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe {
            let key_bytes = key.as_bytes();
            let found =
                externs::state::has_at(store_idx, ord, key_bytes.as_ptr(), key_bytes.len() as u32);
            return found == 1;
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    false
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn get_last<K: AsRef<str>>(store_idx: u32, key: K) -> Option<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe {
            let key_bytes = key.as_bytes();
            let output_ptr = memory::alloc(8);
            let found = externs::state::get_last(
                store_idx,
                key_bytes.as_ptr(),
                key_bytes.len() as u32,
                output_ptr as u32,
            );

            return if found == 1 {
                Some(memory::get_output_data(output_ptr))
            } else {
                None
            };
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    None
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn has_last<K: AsRef<str>>(store_idx: u32, key: K) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe {
            let key_bytes = key.as_bytes();
            let found =
                externs::state::has_last(store_idx, key_bytes.as_ptr(), key_bytes.len() as u32);
            return found == 1;
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    false
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn get_first<K: AsRef<str>>(store_idx: u32, key: K) -> Option<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe {
            let key_bytes = key.as_bytes();
            let output_ptr = memory::alloc(8);

            let found = externs::state::get_first(
                store_idx,
                key_bytes.as_ptr(),
                key_bytes.len() as u32,
                output_ptr as u32,
            );

            return if found == 1 {
                Some(memory::get_output_data(output_ptr))
            } else {
                None
            };
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    None
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn has_first<K: AsRef<str>>(store_idx: u32, key: K) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe {
            let key_bytes = key.as_bytes();
            let found =
                externs::state::has_first(store_idx, key_bytes.as_ptr(), key_bytes.len() as u32);
            return found == 1;
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    false
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<[u8]>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let value = value.as_ref();

        unsafe {
            externs::state::set(
                ord,
                key.as_ptr(),
                key.len() as u32,
                value.as_ptr(),
                value.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_if_not_exists<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<[u8]>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let value = value.as_ref();

        unsafe {
            externs::state::set_if_not_exists(
                ord,
                key.as_ptr(),
                key.len() as u32,
                value.as_ptr(),
                value.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn append<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<[u8]>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let value = value.as_ref();

        unsafe {
            externs::state::append(
                ord,
                key.as_ptr(),
                key.len() as u32,
                value.as_ptr(),
                value.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn delete_prefix<K: AsRef<str>>(ord: i64, prefix: K) {
    #[cfg(target_arch = "wasm32")]
    {
        let prefix = prefix.as_ref();

        unsafe { externs::state::delete_prefix(ord, prefix.as_ptr(), prefix.len() as u32) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn delete_key<K: AsRef<str>>(ord: i64, key: K) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::delete_key(ord, key.as_ptr(), key.len() as u32) }
    }
}

/// Encodes keys as the `delete_keys` host function payload: for each key, its byte length as a
/// little-endian `u32` followed by its UTF-8 bytes. There is no count header, the engine reads
/// to the end of the payload.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn encode_delete_keys<I>(keys: I) -> Vec<u8>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let mut payload = Vec::new();
    for key in keys {
        let key = key.as_ref();
        payload.extend_from_slice(&(key.len() as u32).to_le_bytes());
        payload.extend_from_slice(key.as_bytes());
    }
    payload
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn delete_keys<I>(ord: i64, keys: I)
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let payload = encode_delete_keys(keys);
        if payload.is_empty() {
            return;
        }

        unsafe { externs::state::delete_keys(ord, payload.as_ptr(), payload.len() as u32) }
    }
}

#[cfg(test)]
mod delete_keys_tests {
    use super::encode_delete_keys;

    #[test]
    fn empty_input_gives_empty_payload() {
        assert!(encode_delete_keys(Vec::<String>::new()).is_empty());
    }

    #[test]
    fn little_endian_length_prefixes() {
        assert_eq!(
            encode_delete_keys(["ab", "", "c"]),
            vec![2, 0, 0, 0, b'a', b'b', 0, 0, 0, 0, 1, 0, 0, 0, b'c']
        );
    }

    #[test]
    fn length_is_in_bytes_for_multibyte_utf8() {
        // "é" = 2 bytes, "€" = 3 bytes
        assert_eq!(
            encode_delete_keys(&["é€".to_string()]),
            vec![5, 0, 0, 0, 0xC3, 0xA9, 0xE2, 0x82, 0xAC]
        );
    }

    #[test]
    fn length_above_one_byte() {
        let key = "x".repeat(258);
        let payload = encode_delete_keys([key.as_str()]);
        assert_eq!(&payload[..4], &[2, 1, 0, 0]);
        assert_eq!(payload.len(), 4 + 258);
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn add_bigint<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<BigInt>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let big_int = value.as_ref();
        let data: String = big_int.into();

        unsafe {
            externs::state::add_bigint(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn add_int64<K: AsRef<str>>(ord: i64, key: K, value: i64) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::add_int64(ord, key.as_ptr(), key.len() as u32, value) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn add_float64<K: AsRef<str>>(ord: i64, key: K, value: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::add_float64(ord, key.as_ptr(), key.len() as u32, value) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn add_bigdecimal<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<BigDecimal>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let big_decimal = value.as_ref();
        let data: String = big_decimal.into();

        unsafe {
            externs::state::add_bigdecimal(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_min_int64<K: AsRef<str>>(ord: i64, key: K, value: i64) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::set_min_int64(ord, key.as_ptr(), key.len() as u32, value) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_min_bigint<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<BigInt>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let big_int = value.as_ref();
        let data: String = big_int.into();

        unsafe {
            externs::state::set_min_bigint(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_min_float64<K: AsRef<str>>(ord: i64, key: K, value: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::set_min_float64(ord, key.as_ptr(), key.len() as u32, value) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_min_bigdecimal<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<BigDecimal>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let big_decimal = value.as_ref();
        let data: String = big_decimal.into();

        unsafe {
            externs::state::set_min_bigdecimal(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_max_int64<K: AsRef<str>>(ord: i64, key: K, value: i64) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::set_max_int64(ord, key.as_ptr(), key.len() as u32, value) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_max_bigint<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<BigInt>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let big_int = value.as_ref();
        let data: String = big_int.into();

        unsafe {
            externs::state::set_max_bigint(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_max_float64<K: AsRef<str>>(ord: i64, key: K, value: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();

        unsafe { externs::state::set_max_float64(ord, key.as_ptr(), key.len() as u32, value) }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_max_bigdecimal<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<BigDecimal>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let big_decimal = value.as_ref();
        let data: String = big_decimal.into();

        unsafe {
            externs::state::set_max_bigdecimal(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_sum_bigint<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<str>,
    String: From<V>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let data: String = value.into();

        unsafe {
            externs::state::set_sum_bigint(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_sum_bigdecimal<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<str>,
    String: From<V>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let data: String = value.into();

        unsafe {
            externs::state::set_sum_bigdecimal(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_sum_int64<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<str>,
    String: From<V>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let data: String = value.into();

        unsafe {
            externs::state::set_sum_int64(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn set_sum_float64<K, V>(ord: i64, key: K, value: V)
where
    K: AsRef<str>,
    V: AsRef<str>,
    String: From<V>,
{
    #[cfg(target_arch = "wasm32")]
    {
        let key = key.as_ref();
        let data: String = value.into();

        unsafe {
            externs::state::set_sum_float64(
                ord,
                key.as_ptr(),
                key.len() as u32,
                data.as_ptr(),
                data.len() as u32,
            )
        }
    }
}
