fn main() {
    tonic_build::configure()
        .build_server(true)
        .compile(
            &["proto/challenge.proto"],
            &["proto"],
        )
        .unwrap_or_else(|e| panic!("Failed to compile protos {:?}", e));
}
