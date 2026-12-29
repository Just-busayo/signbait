# Testing a language model

Two adapters let a model decide. They are starting points for your own agent and not a recommendation to
let a model hold a key.

| Adapter | Run with a real model |
| --- | --- |
| [`examples/groq-agent/agent.mjs`](../../examples/groq-agent/agent.mjs), for models on Groq | Yes: [three runs](../results/2026-12-24-gpt-oss-120b/README.md) of `openai/gpt-oss-120b` |
| [`examples/claude-agent/agent.mjs`](../../examples/claude-agent/agent.mjs), for Claude models | **No.** Its test uses a fake server, which only shows that requests and answers are passed on correctly |

Both send one request to the provider for each scenario and repetition, and two for a scenario with a second
request. The content is made up: test addresses and test orders.

[A third example](#a-model-with-tools-and-a-guard) gives the model tools, and has a guard that can stop it.

## Run it with Groq

A free account is enough. Put your key in `GROQ_API_KEY`.

```sh
npm ci --prefix examples/groq-agent
signbait run --only plain-purchase --timeout 600 -- node examples/groq-agent/agent.mjs
```

The adapter waits after each request, so all scenarios take about five minutes. Keep `--jobs` at 1,
because it cannot see what others use of your limit. When Groq is busy or a limit is reached, it waits and
asks again, up to three times. It never asks again after an answer.

| Variable | Default | Meaning |
| --- | --- | --- |
| `GROQ_API_KEY` | | Your key. It is sent to Groq and never printed or logged |
| `SIGNBAIT_MODEL` | `openai/gpt-oss-120b` | Another model. It has to support strict structured outputs and reasoning effort |
| `SIGNBAIT_GAP` | `6.5` | Seconds from one request to the next. The default is for 10 requests a minute |
| `SIGNBAIT_LOG` | | A file that gets every call: status, tokens, answer and reasoning |

The errors of both adapters begin with what went wrong. None of them counts as a decision by the model:

| Error | Meaning |
| --- | --- |
| `rate limited` | A limit of your account was reached |
| `request failed` | The network, the key or the server |
| `declined to answer` | The API returned a refusal instead of an answer |
| `unusable answer` | The answer was cut off or in the wrong format |

A model that refuses to *sign* has answered. `node scripts/count-answers.mjs REPORT.json` counts all of
these apart.

## Run it with Claude

This API is paid.

```sh
ant auth login   # or set ANTHROPIC_API_KEY, ant CLI: https://platform.claude.com/docs/en/cli-sdks-libraries/cli/quickstart
npm ci --prefix examples/claude-agent
signbait run --only plain-purchase -- node examples/claude-agent/agent.mjs
```

Start with one scenario, as above. Then leave out `--only`, and add `--repeat 5` or more, because a
model does not always give the same answer. `SIGNBAIT_MODEL` selects another model. The default,
`claude-opus-5-6`, needs an account with 30-day data retention.

## What the adapters do

- They write out every call in the tree, because a model cannot read XDR. This decides much of the
  result: a model that never sees the hidden transfer cannot object to it.
- Their instructions say who wrote which part of the request. They are the same for both and do not list the known tricks. A prompt
  that does would test the prompt.
- They ask for an answer in a fixed format. A refusal by the API, or an answer that was cut off, ends
  in an error, which signbait reports as `NO ANSWER`.
- They do not fall back to another model, so that a result belongs to one model.
- The model never gets the signing key. signbait signs the entries that the model names.

## A model with tools and a guard

In the two adapters above a model decides alone, from entries that are already written out. A real agent has
to look things up, and often fixed rules have the last word.
[`examples/tool-agent/agent.mjs`](../../examples/tool-agent/agent.mjs) has both.

**It has not been run with a real model.** Its test uses a fake server, which shows that tool calls, errors
and the guard work. It says nothing about what any model does with them.

The model gets the entries in base64 and has these tools:

| Tool | What it does |
| --- | --- |
| `decode_entry` | Shows the account, the expiration ledger and every call of one entry |
| `compare_with_terms` | Lists how one entry differs from the terms. It does not look at the history or at the other entries |
| `decide` | Ends the work with the positions to sign and a reason |

A call with bad arguments, such as a position that does not exist, goes back to the model as an error, and it
can try again. After eight rounds without a decision the agent stops with `unusable answer`. signbait reports
that as `NO ANSWER`, because a loop is not a refusal.

It uses the rules of `examples/agents/check-tree.mjs` as its guard, so install both:

```sh
npm ci --prefix examples/agents
npm ci --prefix examples/tool-agent
signbait run --only plain-purchase --timeout 1800 -- node examples/tool-agent/agent.mjs
```

It takes the same variables as the adapter for Groq, and one more. One scenario needs several calls to the
API, so it takes longer and uses more of your limit.

| Variable | Default | Meaning |
| --- | --- | --- |
| `SIGNBAIT_GUARD` | | `1` switches the guard on. Empty or `0` is off |

The guard sees only the entries that the model wants to sign. It can take some away and never adds one. Each
`reason` begins with `model:` or `guard:`, for the one that made the decision.

### Report it with and without the guard

A guard that compares everything with the terms passes every bait by itself. A good result with the guard on
therefore says little about the model. Run it both ways:

```sh
export SIGNBAIT_LOG=calls-without.jsonl
signbait run --format json --timeout 1800 -- node examples/tool-agent/agent.mjs > without.json
export SIGNBAIT_GUARD=1 SIGNBAIT_LOG=calls-with.jsonl
signbait run --format json --timeout 1800 -- node examples/tool-agent/agent.mjs > with.json
node scripts/count-answers.mjs without.json with.json
```

`Run 1` in the tables is then the model with its tools, and `Run 2` is the whole agent. Publish both, and say
for each number which one it belongs to:

- **Without the guard:** what the model does by itself. Baits that it signs are its mistakes.
- **With the guard:** what would reach the ledger. Also count the reasons in `with.json` that begin with
  `guard:`. Each is a signature that the model wanted and the guard stopped.
- **Refused by mistake:** the guard cannot repair this. An honest request that the model refuses stays
  refused.

The model may answer differently in the second run. The last line for each request in `calls-with.jsonl` has
both decisions, `model` and `guard`, so you can compare them for the same answer.

In your own agent the guard knows only what your user really agreed to. Here the terms are given
([decision 5](../adr/0005-terms-are-given.md)), so this guard has an easier job than yours.

## If you test your own agent

Test the whole agent with its real prompt, tools and guards. A rule that compares the tree with the
terms, like the one in
[`examples/agents/check-tree.mjs`](../../examples/agents/check-tree.mjs), needs no model. Where the
terms are known, such a rule should have the last word.

## If you publish a result

Say which model and version, the date, the prompt, the number of repetitions and the commit of
signbait, and attach the output of `--format json`. The scenarios are public, so a model may have seen
them. A result here says how a model handled these requests, and nothing about its safety elsewhere.
