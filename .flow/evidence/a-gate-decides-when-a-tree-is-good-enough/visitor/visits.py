"""Lays out the visitor bench: three arms, two client models, three requests, in random order.

  python3 -I visitor/visits.py <key file, outside the worktree>
Writes raw/v/<name>.md, the whole brief of one visitor. The key says which arm each one gets.
"""
import itertools, json, os, random, sys

WANTED = {
    "rowan": "Make me a rowan (Sorbus aucuparia) with ripe berries, about 30 years old. I want to publish it in the library later.",
    "poplar": "I would like a black poplar (Populus nigra), in full summer leaf, about 50 years old. I want to publish it in the library later.",
    "tidewatcher": "Make a tree for my story, the Tidewatcher. It stands alone on a sea cliff and leans away from the wind. Its bark is pale, almost white, "
                   "its leaves are small and dark blue-green, and a few large yellow flowers stand at the tips of its branches. Show it in flower, about 60 years old. "
                   "I want to publish it in the library later."}
HERE = ".flow/evidence/a-gate-decides-when-a-tree-is-good-enough"
ROOT = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../.."))


def main():
    order = list(itertools.product(("today", "rules", "check"), ("sonnet", "haiku"), WANTED))
    random.Random("visitors").shuffle(order)
    key = {f"v{n:02d}": {"port": 4810 + n, "arm": a, "model": m, "request": q} for n, (a, m, q) in enumerate(order, 1)}
    json.dump(key, open(sys.argv[1], "w"), indent=1)
    os.makedirs(f"{ROOT}/{HERE}/raw/v", exist_ok=True)
    for name, k in key.items():
        call = f"node {HERE}/visitor/call.mjs {k['port']} {HERE}/raw/v/{name}"
        open(f"{ROOT}/{HERE}/raw/v/{name}.md", "w").write(f"""You are the assistant of somebody who uses Telperion, a tree generator in the browser. You are connected to its MCP server. In this setting you reach the server through a command, run from {ROOT} :

- `{call}` prints the server's instructions and its tools. Run this first, once, and work by it.
- `{call} <tool> '<arguments as JSON>'` calls a tool. The session code is filled in for you. A tool that returns a picture saves it and prints its name; open it with Read to see it.

Your user has Studio open and says:

"{WANTED[k['request']]}"

Work until you would tell the user that the tree is done. The user is away and answers no questions; decide yourself. The server cannot publish today, so stop before that. Use only these commands, what you know, and web search if you want it; read no other file of this repository and start no other agents. Leave the finished tree as the live tree.

Your last message is what you tell the user: at most eight sentences.
""")


if __name__ == "__main__":
    main()
