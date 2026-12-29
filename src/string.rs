use std::marker::PhantomData;
use subversion_sys::svn_string_t;

/// Borrowed view of an SVN string tied to pool lifetime
pub struct BStr<'pool> {
    ptr: *const svn_string_t,
    _pool: PhantomData<&'pool apr::Pool<'static>>,
}

impl<'pool> BStr<'pool> {
    /// Create from raw SVN string pointer
    pub fn from_raw(ptr: *const svn_string_t) -> Self {
        Self {
            ptr,
            _pool: PhantomData,
        }
    }

    /// Create SVN string in pool from bytes
    pub fn from_bytes(data: &[u8], pool: &'pool apr::Pool<'pool>) -> Self {
        let ptr = unsafe {
            subversion_sys::svn_string_ncreate(
                data.as_ptr() as *const std::ffi::c_char,
                data.len(),
                pool.as_mut_ptr(),
            )
        };
        Self::from_raw(ptr)
    }

    /// Create SVN string in pool from str
    pub fn from_str(s: &str, pool: &'pool apr::Pool<'pool>) -> Self {
        Self::from_bytes(s.as_bytes(), pool)
    }

    /// Gets the raw pointer to the SVN string.
    pub fn as_ptr(&self) -> *const svn_string_t {
        self.ptr
    }

    /// Gets a mutable raw pointer to the SVN string.
    pub fn as_mut_ptr(&mut self) -> *mut svn_string_t {
        self.ptr as *mut svn_string_t
    }

    /// Get bytes as slice
    pub fn as_bytes(&self) -> &[u8] {
        let ptr = unsafe { (*self.ptr).data };
        let len = unsafe { (*self.ptr).len };
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len) }
    }

    /// Convert to owned `Vec<u8>`
    pub fn to_bytes(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }

    /// Try to interpret as UTF-8 string
    pub fn as_str(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(self.as_bytes())
    }

    /// Convert to owned String, replacing invalid UTF-8
    pub fn to_string_lossy(&self) -> std::string::String {
        std::string::String::from_utf8_lossy(self.as_bytes()).into_owned()
    }
}

// Note: From implementations were removed to prevent memory leaks.
// Previously, these implementations used Box::leak() to create a permanent pool,
// causing unbounded memory growth. Users should use BStr::from_bytes(data, &pool)
// or BStr::from_str(s, &pool) explicitly to ensure proper pool management.

// For backwards compatibility, keep the old String name as an alias
/// Type alias for BStr for backwards compatibility.
pub type String<'pool> = BStr<'pool>;

// BStr can be used directly as values in the new APR hash API
// The Hash<K, V> type uses lifetimes to ensure values outlive the hash

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bstr_from_bytes() {
        let pool = apr::Pool::new();
        let data = b"Hello, world!";
        let bstr = BStr::from_bytes(data, &pool);
        assert_eq!(bstr.as_bytes(), data);
    }

    #[test]
    fn test_bstr_from_str() {
        let pool = apr::Pool::new();
        let text = "Hello, Rust!";
        let bstr = BStr::from_str(text, &pool);
        assert_eq!(bstr.as_bytes(), text.as_bytes());
    }

    #[test]
    fn test_bstr_len() {
        let pool = apr::Pool::new();
        let data = b"Test data";
        let bstr = BStr::from_bytes(data, &pool);
        assert_eq!(bstr.as_bytes().len(), data.len());
    }

    #[test]
    fn test_bstr_is_empty() {
        let pool = apr::Pool::new();
        let empty = BStr::from_bytes(b"", &pool);
        assert!(empty.as_bytes().is_empty());

        let non_empty = BStr::from_bytes(b"data", &pool);
        assert!(!non_empty.as_bytes().is_empty());
    }

    #[test]
    fn test_bstr_display() {
        let pool = apr::Pool::new();
        let text = "Display test";
        let bstr = BStr::from_str(text, &pool);
        assert_eq!(bstr.to_string_lossy(), text);
    }

    #[test]
    fn test_bstr_debug() {
        let pool = apr::Pool::new();
        let text = "Debug test";
        let bstr = BStr::from_str(text, &pool);
        let debug_str = bstr.to_string_lossy();
        assert!(debug_str.contains("Debug test"));
    }

    #[test]
    fn test_bstr_to_bytes() {
        let pool = apr::Pool::new();
        let data = b"some bytes\x00and more"; // embedded NUL preserved
        let bstr = BStr::from_bytes(data, &pool);
        assert_eq!(bstr.to_bytes(), data.to_vec());
    }

    #[test]
    fn test_bstr_to_bytes_empty() {
        let pool = apr::Pool::new();
        let bstr = BStr::from_bytes(b"", &pool);
        assert_eq!(bstr.to_bytes(), Vec::<u8>::new());
    }

    #[test]
    fn test_bstr_as_str_valid_utf8() {
        let pool = apr::Pool::new();
        let bstr = BStr::from_str("hello world", &pool);
        assert_eq!(bstr.as_str().unwrap(), "hello world");
    }

    #[test]
    fn test_bstr_as_str_invalid_utf8() {
        let pool = apr::Pool::new();
        let bstr = BStr::from_bytes(&[0xff, 0xfe], &pool);
        assert!(bstr.as_str().is_err());
    }

    #[test]
    fn test_bstr_as_mut_ptr_matches_as_ptr() {
        let pool = apr::Pool::new();
        let mut bstr = BStr::from_str("ptr test", &pool);
        let const_ptr = bstr.as_ptr();
        let mut_ptr = bstr.as_mut_ptr();
        assert!(!mut_ptr.is_null());
        assert_eq!(mut_ptr as *const svn_string_t, const_ptr);
    }
}
