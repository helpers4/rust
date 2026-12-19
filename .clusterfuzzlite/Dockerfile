# ClusterFuzzLite build image: the cargo-fuzz targets of fuzz/ are built inside it (see build.sh).
# Pinned by digest; Dependabot (docker ecosystem, see .github/dependabot.yml) keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:6dcc9747714999670c3e4d03fdbd598f39161f6a3dc7424d694e1ea8c097d8f2
COPY . $SRC/rust
COPY .clusterfuzzlite/build.sh $SRC/
WORKDIR $SRC/rust
