#![allow(dead_code)]
use super::challenge::NodeUpdate;
use crate::datastore::Store;
use crate::grpc::challenge::update_client::UpdateClient;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Arc;
use tokio::sync::broadcast::Sender;
use tokio::task::JoinSet;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

struct Connection {
    ds: Arc<Store>,
    tx: Sender<NodeUpdate>,
}

#[derive(Clone)]
struct ConnManager {
    ds: Arc<Store>,
    tx: Sender<NodeUpdate>,
}

impl ConnManager {
    fn init(ds: Arc<Store>, tx: Sender<NodeUpdate>) -> Self {
        Self { ds, tx }
    }

    async fn connect(self, node_ip: String) {
        println!("Connecting to {node_ip}...");
        let mut client = UpdateClient::connect(format!("http://{node_ip}:31373"))
            .await
            .unwrap();

        let rx = self.tx.subscribe();
        let rx_stream = BroadcastStream::new(rx).filter_map(|n| n.ok());
        let response = client.get_updates(rx_stream).await.unwrap();
        let mut resp_stream = response.into_inner();

        let _ = self.tx.send(self.ds.get_localhost().await);

        while let Some(mut update) = resp_stream.message().await.unwrap() {
            println!("Received message");
            // "localhost" IPs need to be changed to the real IP of the counterpart
            if update.ip == "localhost" {
                update.ip = node_ip.clone();
                // since we are connecting TO this server, we have a guarantee that this
                // server is not behind NAT, so we can set it online
                update.online = true;
            }

            // update the entire network in case the information is new
            if self.ds.process_grpc_update(update.clone()).await {
                if let Err(_) = self.tx.send(update.clone()) {
                    println!("tokio broadcast receivers had an issue consuming the channel");
                }
            };
        }
    }
}

// this must panic on failure; app can't start without init nodes
fn load_init_nodes(path: &str) -> Vec<String> {
    let input = File::open(path).unwrap();
    let buffered = BufReader::new(input);
    let mut ips = Vec::new();
    for line in buffered.lines() {
        ips.push(line.unwrap());
    }
    ips
}

pub async fn init_connections(ds: Arc<Store>, tx: Sender<NodeUpdate>) {
    let mut nodes = load_init_nodes("detee_challenge_nodes");
    // we rotate online and offline nodes, to constantly check new nodes
    let mut only_online_nodes = true;
    loop {
        let mut set = JoinSet::new();
        for node in nodes {
            let conn = ConnManager::init(ds.clone(), tx.clone());
            set.spawn(conn.connect(node));
        }
        while let Some(_) = set.join_next().await {}
        nodes = ds.get_random_nodes(only_online_nodes).await;
        only_online_nodes = !only_online_nodes;
    }
}
