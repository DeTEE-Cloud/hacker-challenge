FROM occlum/occlum:latest-ubuntu20.04
COPY challenge.sh /challenge.sh
COPY challenge.tar.gz /challenge.tar.gz
WORKDIR /
ENTRYPOINT ["/challenge.sh"]
