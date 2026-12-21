use laravel::config::Section;

/// Akun pemilik aplikasi yang selalu mendapat fitur Pro tanpa kode lisensi.
#[derive(Debug, Clone, Section)]
pub struct ProOwners {
    #[env("PRO_OWNER_EMAILS", separator = ",")]
    pub emails: Vec<String>,
}
