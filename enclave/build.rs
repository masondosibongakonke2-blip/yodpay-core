fn main() {
    cc::Build::new()
        .cpp(true)
        .file("enclave/enclave.cpp")
        .flag_if_supported("-std=c++20")
        .compile("enclave");

    println!("cargo:rerun-if-changed=enclave/enclave.cpp");
    println!("cargo:rerun-if-changed=enclave/enclave.hpp");
}
