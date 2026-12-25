// The signed contact model as a JavaScript module, on the pinned questions.
// usage: node time_model.mjs MODEL.mjs QUESTIONS.txt ANSWERS.txt
import fs from "node:fs";
import path from "node:path";

const [module, questions, answers] = process.argv.slice(2).map(p => path.resolve(p));
const model = (await import(module)).default;

const list = items => items.reduceRight((tail, head) => ({$: "Con", head, tail}), {$: "Nil"});
const point = ([x, y, z]) => ({$: "Point", x: +x, y: +y, z: +z});
const split = text => text === "-" ? [] : text.split(",");

function solid(text) {
  const [tag, x, y, z, dx, dy, dz] = text.split(":");
  return {$: "Solid", tag: +tag, low: point([x, y, z]), dx_pred: dx - 1, dy: +dy, dz_pred: dz - 1};
}

function query(text) {
  const [kind, x, y, z, ...steps] = text.split(":");
  if (kind === "E") return {$: "EmptyRoute"};
  if (kind === "S") return {$: "Stand", foot: point([x, y, z])};
  const step = s => ({$: s[0], [s[0].toLowerCase()]: +s.slice(1)});
  return {$: "Route", start: point([x, y, z]), steps: list(steps.map(step))};
}

const scenes = fs.readFileSync(questions, "utf8").trim().split("\n").map(line => {
  const [label, half, height, solids, queries] = line.split(" ");
  const body = {$: "Body", half_pred: half - 1, height_pred: height - 1};
  return {label, body, solids: list(split(solids).map(solid)), queries: split(queries).map(query)};
});
const show = a => a.$ === "Clear" ? "-" : [a.leg, a.distance, a.rank, a.tag].join(":");
const got = scenes.map(s =>
    `${s.label} ${s.queries.map(q => show(model.first(s.body, s.solids, q))).join(",")}\n`);
console.log(got.join("") === fs.readFileSync(answers, "utf8") ? "same answers" : "DIFFERENT");

const count = scenes.reduce((n, s) => n + s.queries.length, 0);
for (let round = 0; round < 6; round++) {
  const started = process.hrtime.bigint();
  for (const s of scenes) for (const q of s.queries) model.first(s.body, s.solids, q);
  const each = Number(process.hrtime.bigint() - started) / count / 1000;
  console.log(`${count} questions, ${each.toFixed(1)} us each`);
}
console.log(`${Math.round(process.memoryUsage().rss / 2 ** 20)} MB`);

// One leg among n floors, none in the way.
for (const n of [1000, 5000]) {
  const floors = Array.from({length: n}, (_, i) => solid(`${i}:${4000 * i}:0:0:4000:0:4000`));
  const [body, leg] = [{$: "Body", half_pred: 499, height_pred: 17999}, query("R:2000:0:2000:X6000")];
  try {
    const all = list(floors);
    let best = Infinity;
    for (let i = 0; i < 50; i++) {
      const started = process.hrtime.bigint();
      model.first(body, all, leg);
      best = Math.min(best, Number(process.hrtime.bigint() - started));
    }
    console.log(`${n} solids: ${Math.round(best / n)} ns for each solid`);
  } catch (error) {
    console.log(`${n} solids: ${error.message}`);
  }
}
