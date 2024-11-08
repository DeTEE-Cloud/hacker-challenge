pub mod client;
pub mod server;
use crate::{datastore::NodeInfo, NodeUpdate};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub mod challenge {
    tonic::include_proto!("challenge");
}

impl From<(String, NodeInfo)> for NodeUpdate {
    fn from((ip, info): (String, NodeInfo)) -> Self {
        NodeUpdate {
            ip: ip.to_string(),
            started_at: Some(prost_types::Timestamp::from(info.started_at)),
            keepalive: Some(prost_types::Timestamp::from(info.keepalive)),
            mint_requests: info.mint_requests,
            mints: info.mints,
            ratls_conns: info.ratls_conns,
            ratls_attacks: info.ratls_attacks,
            public: info.public,
        }
    }
}

impl From<NodeUpdate> for (String, NodeInfo) {
    fn from(val: NodeUpdate) -> Self {
        let ip = val.ip;
        let started_at: SystemTime = match val.started_at {
            Some(ts) => {
                let duration = Duration::new(ts.seconds as u64, ts.nanos as u32);
                UNIX_EPOCH.checked_add(duration).unwrap_or(SystemTime::now())
            }
            None => SystemTime::now(),
        };
        let keepalive: SystemTime = match val.keepalive {
            Some(ts) => {
                let duration = Duration::new(ts.seconds as u64, ts.nanos as u32);
                UNIX_EPOCH.checked_add(duration).unwrap_or(SystemTime::now())
            }
            None => SystemTime::now(),
        };
        let self_info = NodeInfo {
            started_at,
            keepalive,
            mint_requests: val.mint_requests,
            mints: val.mints,
            ratls_conns: val.ratls_conns,
            ratls_attacks: val.ratls_attacks,
            public: val.public,
        };
        (ip, self_info)
    }
}
