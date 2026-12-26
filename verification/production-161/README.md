# The editor's histories against three signed models (#161)

The owner signed three Bend laws about opening maps, changing them, Undo and Redo: [#183](../ordinary-history-161/README.md), [R2](../typed-height-history-r2/README.md) and [#196](../mixed-history-161/README.md). They are proofs about models, not about the Rust code. Here the signed models themselves answer 2,524 generated histories, and the normal suite does the same things in a real `Session` and compares every step. No signed law, model or proof changed. [`verification/production-97`](../production-97/README.md) does the same for movement.

| File | Holds |
| --- | --- |
| [histories.bend](histories.bend) | Runs the signed models. It has the format of the questions and the answers |
| [heights.txt](heights.txt) | #183's answers to 1,016 histories of Open, Wall Height, Undo and Redo on 1 to 4 maps, with new, equal and refused heights |
| [sets.txt](sets.txt) | R2's answers to 508 more. Each map has a fixed list of heights |
| [starts.txt](starts.txt) | #196's answers to 1,000 histories on its two fixed projects, which also set the Start and turn it. In one project both maps have a Tile Space #18 |

The questions aren't kept, only a hash of each in front of its answer. The [test](../../crates/editor-model/src/bend_histories.rs) makes them again and checks the hash. Every history keeps to its law's rules, and `histories.bend` stops at one that doesn't. It also runs both models that a law compares, and stops if they differ.

## What is compared

After every step, on every map and not only the open one:

- what happened: opened, changed, already so, refused, undone, redone or nothing left
- which map is open, and everything on each map
- how many steps Undo and Redo have
- each map's revision: a change makes a new one, and Undo and Redo bring the old one back

At the end, every revision that Undo and Redo keep on every map, with what was on the map. In #183 and R2, 24 histories have 200 steps. The test requires that each of them goes past the 50 that Undo keeps, and that some then undo back to the oldest step left. #196 allows 24 steps, so none of its histories gets there.

This is agreement on these histories, not a proof about the Rust code. It leaves out every other kind of edit, saving, and the way from a key or a button to the `Session`. [Two other tests](../../docs/reviews/I161-PRODUCTION-COVERAGE.md#generated-histories) cover the first and the last without a signed model.

## Making the answers again

Needed when the test asks other histories: it then says that the answers are out of date. With the pinned [Bend 2.0.41](../toolchains/bend-2.0.41/README.md), from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked -p editor-model --lib write_questions -- --ignored
answers=verification/production-161
for name in heights sets starts; do
    questions=target/tmp/production-161/$name
    rm -rf $questions.d && mkdir $questions.d && split -C 10000 -a 3 $questions $questions.d/
    bend $answers/histories.bend $questions.d/* > target/tmp/answers.txt && mv target/tmp/answers.txt $answers/$name.txt
done
(cd $answers && sha256sum *.bend *.txt > SOURCES.sha256)
```

Then put the hash of `SOURCES.sha256` in `tools/verify.sh`, which checks these files, that none is missing or added, and nothing else: no check runs Bend. This takes about half a minute.
