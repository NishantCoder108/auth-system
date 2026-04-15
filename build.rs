fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::compile_protos("proto/authentication.proto")?; //before compiling actual crate, it will first compile and then compile crate
    Ok(())
}
