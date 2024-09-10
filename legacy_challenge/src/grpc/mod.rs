pub mod server;
pub mod client;

pub mod challenge {
    tonic::include_proto!("challenge");
}
