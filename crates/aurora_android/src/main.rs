fn main() -> Result<(), slint::PlatformError> {
    let db_path = std::path::PathBuf::from("data").join("aurora_mobile_preview.db");
    aurora_android::run_app(db_path)
}
