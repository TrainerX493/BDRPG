source compare.sh
sha256sum --check freeze.sha256
git -C "$WT-Q" diff --binary | cmp - phases.patch
pair Q-prep
pair Q-list
for i in 1 2 3; do
  pair Q-exact-2-$i
  pair Q-exact-3-$i
done
sha256sum --check freeze.sha256
