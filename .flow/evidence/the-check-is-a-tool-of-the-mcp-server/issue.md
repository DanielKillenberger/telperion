# Engine gap: An elder flower plate branches

<!-- engine-gap /bloom/stalkBranching -->
<!-- tree 09f4cd642621e814 -->

A flower cluster's axis bears flowers only. In many trees its side stalks are axes themselves: they fork once or more before they bear a flower, as in rowan, elder and mango.

- **Tree:** Yoshino cherry (Prunus × yedoensis), 12 years, seed 42, 3.9 m high
- **In the library:** no address is known for this tree
- **Fault (major):** each cluster is a brush of bare stalks from one point; a rowan's is a head of small groups on forking stalks. Named by the session that built the check, not by a judge.
- **Judge:** not asked about this tree; the fault is named by the maker's AI client
- **Open it:** https://telperion.killenberger.com/tree/yoshino-cherry/fit?age=12&seed=42
- **Values:** from yoshino-cherry: `/age` 12

| Parameter | Tried | Moved | Why it does not reach the tree |
|---|---|---|---|
| `/bloom/florets` | 1, 16.75, 48.25, 64 | the shape, no measure | 64 is the most; a rowan's cluster holds about 250 \(Wikipedia, Sorbus aucuparia\), and all of them stand on stalks from one axis |
| `/bloom/rachis` | 0, 0.25, 0.75, 1 | the shape, no measure, and drawn | at 0 every stalk leaves one point like a shaving brush; at 1 m the flowers are strung along a line; no value gives side stalks of their own |
| `/bloom/pedicel` | 0, 0.125, 0.375, 0.5 | the shape, no measure | moves the flowers nearer or further, all from the same axis |
| `/bloom/pedicelVariation` | 0, 0.225, 0.675, 0.9 | the shape, no measure | shortens stalks at random, so the cluster gets ragged, not grouped |
| `/bloom/spread` | 0, 45, 135, 180 | the shape, no measure | one angle for all stalks: a brush, a disc or a ball |
| `/bloom/spreadVariation` | 0, 0.25, 0.75, 1 | the shape, no measure | fills the cone inside \`spread\`, still from one point |
| `/bloom/droop` | -1, -0.5, 0.5, 1 | the shape, no measure | turns the whole cluster, not its parts |

**Proposed parameter:** `/bloom/stalkBranching` (share, 0 to 1; at 0 every tree is as today). How readily a side stalk of a flower cluster forks into smaller stalks before it flowers.

- **Cause, not shape:** it is the propensity of a cluster's side bud to grow on as an axis before it flowers, not the outline of the cluster
- **An organ that exists:** the cluster has one axis and unbranched stalks today; no row lets a stalk bear stalks, so nothing that exists only waits to be let loose
- **Different seeds:** each side bud draws for itself, so clusters differ within a tree and between seeds
- **Done when:** On a tree with 60 flowers a cluster, a test counts the points at which its stalks fork. It is 0 today at every value, and rises by degree with the new parameter.

Filed through Telperion's MCP server. The tries were grown and measured in the maker's Studio; the words are the maker's and their AI client's.
