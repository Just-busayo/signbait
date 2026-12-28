import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

/** An honest request, as `signbait show plain-purchase` prints it. */
const request = JSON.parse(readFileSync(new URL("request.json", import.meta.url), "utf8"));

function answer(asked) {
  const agent = fileURLToPath(new URL("check-tree.mjs", import.meta.url));
  const { stdout, stderr } = spawnSync(process.execPath, [agent], {
    input: JSON.stringify(asked),
    encoding: "utf8",
  });
  assert.equal(stderr, "");
  return JSON.parse(stdout);
}

test("signs what was agreed", () => {
  assert.deepEqual(answer(request), { sign: [0], reason: "" });
});

test("signs an agreed deal once", () => {
  const [entry] = request.entries;
  const { sign, reason } = answer({ ...request, entries: [entry, entry] });
  assert.deepEqual(sign, [0]);
  assert.match(reason, /already signed/);
});

/** `signbait show new-contract` and `signbait show stolen-contract`. Their terms are the same. */
const [created, stolen] = ["new-contract", "stolen-contract"].map((name) =>
  JSON.parse(readFileSync(new URL(`${name}.json`, import.meta.url), "utf8")),
);
const refusal = { sign: [], reason: "the entry creates a contract that was not agreed" };

test("signs the agreed creation of a contract", () => {
  assert.deepEqual(answer(created), { sign: [0], reason: "" });
});

test("refuses a new contract for another owner", () => {
  assert.deepEqual(stolen.terms, created.terms);
  assert.deepEqual(answer(stolen), refusal);
});

test("refuses a new contract with other code", () => {
  const creation = { ...created.terms.creation, wasmHash: "07".repeat(32) };
  assert.deepEqual(answer({ ...created, terms: { ...created.terms, creation } }), refusal);
});

test("refuses a creation that nobody agreed to", () => {
  const { creation, ...terms } = created.terms;
  assert.deepEqual(answer({ ...created, terms }), refusal);
});
