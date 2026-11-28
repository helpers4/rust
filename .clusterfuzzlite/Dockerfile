# ClusterFuzzLite build image: the cargo-fuzz targets of fuzz/ are built inside it (see build.sh).
# Pinned by digest; Dependabot (docker ecosystem, see .github/dependabot.yml) keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:8d2315aeda612bc4176bf20057a72db2a7f61cdf4a8699829c147ab5af02d234
COPY . $SRC/rust
COPY .clusterfuzzlite/build.sh $SRC/
WORKDIR $SRC/rust
