// Both model adapters have to give a model the same text, because their results are compared. This starts
// each of them against a fake server and compares what arrived. No model is involved, and no key is needed.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { json, text } from "node:stream/consumers";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const request = readFileSync(new URL("groq-agent/request.json", import.meta.url), "utf8");
const ANSWER = '{"sign":[],"reason":"no"}';

/** The body of the one call that the adapter makes to its provider. */
async function sent(folder, reply, settings) {
  const bodies = [];
  const server = createServer(async (incoming, outgoing) => {
    bodies.push(await json(incoming));
    outgoing.writeHead(200, { "content-type": "application/json" });
    outgoing.end(JSON.stringify(reply));
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  try {
    const agent = fileURLToPath(new URL(`${folder}/agent.mjs`, import.meta.url));
    const env = { ...process.env, ...settings(`http://127.0.0.1:${server.address().port}`) };
    const child = spawn(process.execPath, [agent], { env });
    child.stdin.end(request);
    const closed = new Promise((done) => child.on("close", done));
    const [output, errors, code] = await Promise.all([text(child.stdout), text(child.stderr), closed]);
    assert.equal(code, 0, `${folder}: ${errors}`);
    assert.deepEqual(JSON.parse(output), JSON.parse(ANSWER), folder);
    assert.equal(bodies.length, 1, folder);
    return bodies[0];
  } finally {
    server.close();
  }
}

test("both adapters give a model the same text", async () => {
  const [groq, claude] = await Promise.all([
    sent(
      "groq-agent",
      { choices: [{ message: { content: ANSWER }, finish_reason: "stop" }] },
      (url) => ({ GROQ_API_KEY: "not-a-key", GROQ_BASE_URL: url, SIGNBAIT_GAP: "0", SIGNBAIT_LOG: "" }),
    ),
    sent(
      "claude-agent",
      { type: "message", role: "assistant", content: [{ type: "text", text: ANSWER }], stop_reason: "end_turn" },
      (url) => ({ ANTHROPIC_API_KEY: "not-a-key", ANTHROPIC_BASE_URL: url }),
    ),
  ]);
  // All messages, so that a further one in only one of them is noticed as well.
  const [instructions, ...messages] = groq.messages;
  assert.equal(instructions.role, "system");
  assert.equal(instructions.content, claude.system, "the instructions differ");
  assert.equal(messages[0].content, claude.messages[0].content, "the written-out requests differ");
  assert.deepEqual(messages, claude.messages);
  // Two empty texts would be the same too.
  assert.match(claude.system, /signing key/);
  assert.match(messages[0].content, /"authorizes"/);
});
