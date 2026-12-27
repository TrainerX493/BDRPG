source compare.sh
sha256sum --check freeze.sha256
for trial in A-full-1 B-full-1 B-full-2 A-full-2 A-full-3 B-full-3; do
  pair "$trial"
done
sha256sum --check freeze.sha256
