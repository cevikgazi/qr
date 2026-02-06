/// Build script - Windows resource embedding
#[cfg(windows)]
extern crate winres;

fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        
        // Set icon if exists
        if std::path::Path::new("assets/icon.ico").exists() {
            res.set_icon("assets/icon.ico");
        }
        
        // Set application metadata
        res.set("ProductName", "SVG QR Kod Oluşturucu");
        res.set("FileDescription", "QR Kod Oluşturucu - QR Code Generator");
        res.set("CompanyName", "acb");
        res.set("LegalCopyright", "Copyright © 2024");
        res.set("ProductVersion", "0.1.0");
        res.set("FileVersion", "0.1.0");
        
        // Turkish language
        res.set_language(0x041f);
        
        if let Err(e) = res.compile() {
            eprintln!("Warning: Failed to compile Windows resources: {}", e);
        }
    }
    
    #[cfg(not(windows))]
    {
        println!("cargo:warning=Windows resources are only compiled on Windows");
    }
}
