FROM occlum/occlum:latest-ubuntu20.04
COPY challenge.sh /challenge.sh
COPY challenge.tar.gz /challenge.tar.gz
COPY challenge.qcnl.conf /etc/sgx_default_qcnl.conf
WORKDIR /
ENTRYPOINT ["/challenge.sh"]
