# ClusterFuzzLite build image: the cargo-fuzz targets of fuzz/ are built inside it (see build.sh).
# Pinned by digest; Dependabot (docker ecosystem, see .github/dependabot.yml) keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:a31c846ff55a025774ff295f6d9167d3741dccd8dece639ec77f66450c082499
COPY . $SRC/rust
COPY .clusterfuzzlite/build.sh $SRC/
WORKDIR $SRC/rust
