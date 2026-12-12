# ClusterFuzzLite build image: the cargo-fuzz targets of fuzz/ are built inside it (see build.sh).
# Pinned by digest; Dependabot (docker ecosystem, see .github/dependabot.yml) keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:44ed96e71c8e1123618695f19e2ff18801db978a919ef97fbd5fd9d21b880fa9
COPY . $SRC/rust
COPY .clusterfuzzlite/build.sh $SRC/
WORKDIR $SRC/rust
