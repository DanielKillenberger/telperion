// Stand-ins for GitHub's issues and the judge's model, for a rehearsal of
// check_tree and file_engine_gap (docs/remote-mcp-deploy.md). Nothing leaves this machine.
// GET /seen returns every issue, comment and question they were given.
import { createServer } from "node:http";

const port = Number(process.argv[2] ?? 8790);
const issues = [], comments = {}, asked = [];
const compared = Object.fromEntries(["trunk", "forking", "crown", "bark", "leaves", "flowers_and_fruit"].map(question => [question, { photograph: "none", ours: "stand-in" }]));
const judged = { compared, findings: [{ letter: "T", severity: "major", text: "stand-in: a straight pole, should lean" }] };
const sorted = { faults: [{ fault: 1, moves: [{ row: "/traits/form/wanderRadPerM", to: 1.5, why: "stand-in: the trunk winds" }], gap: "", issue: 0 }] };

createServer(async (request, response) => {
  let text = "";
  for await (const chunk of request) text += chunk;
  const body = text ? JSON.parse(text) : null;
  const { pathname } = new URL(request.url, "http://localhost");
  const reply = (value, status = 200) => response.writeHead(status, { "Content-Type": "application/json" }).end(JSON.stringify(value));
  const of = pathname.match(/\/issues\/(\d+)\/comments$/)?.[1];
  if (pathname === "/seen") return reply({ issues, comments, asked });
  if (pathname === "/v1/messages") {
    asked.push(body);
    return reply({ stop_reason: "end_turn", content: [{ type: "text", text: JSON.stringify(body.output_config.format.schema.properties.compared ? judged : sorted) }] });
  }
  if (of) {
    const list = comments[of] ??= [];
    if (body) list.push(body);
    return body ? reply({ html_url: `http://localhost:${port}/issues/${of}` }, 201) : reply(list);
  }
  if (!pathname.endsWith("/issues")) return reply({}, 404);
  if (!body) return reply(issues);
  issues.push({ number: issues.length + 1, html_url: `http://localhost:${port}/issues/${issues.length + 1}`, ...body });
  return reply(issues.at(-1), 201);
}).listen(port, () => console.log(`stand-ins on http://localhost:${port}`));
