# What the grower does at a limb's own end (29 Dec 2026)

**No limb carries a shoot of its own at its end, on conifers or on broadleaves.** Every leafy shoot is seated beside the limb's last internode, from 0.42 of its length to just short of its end, and leaves sideways at the species' insertion angle (`grow/twigs.rs`, the loop over `n_twigs`). The internode itself stops at its own thickness, as a peg. So the bare end is no accident of the fit.

Measured at ten years, over all living limb ends (`straightest`: angle between the limb's way and the shoot nearest to it):

| | straightest shoot, median | ends some shoot goes on from within 15° |
|---|---|---|
| hinoki (hand fit) | 72° | 10 % |
| red cedar (hand fit) | 92° | 11 % |
| sugi (hand fit) | 63° | 3 % |
| Norway spruce | 74° | 8 % |
| Scots pine | 42° | 3 % |
| European beech | 39° | 8 % |
| silver birch | 35° | 0 % |
| Oregon white oak | 60° | 0 % |

**Where it shows.** On conifers, because their shoots leave widely and are thin, while the limb ends stout. The spruce's peg is as plain as the hinoki's. The pine bends sharply where its last shoot leaves. On beech and birch the shoots leave at 35 to 39° and are at least as thick as the limb's end, so it reads as a kink, and leaves hide it.

**#541 does not change it.** At its head 7097420d2 the same limbs end in the same pegs, and the table moves by a point at most. It makes the shoots differ in length and thickness, but seats them as before.

**It is one reason the crowns look open.** The limb's end is its best lit place, and there the crown has a bare stub with foliage beside and below it. How much of the openness it explains is not measured.

**The hand fit makes it worse.** I set the hinoki's insertion at 69°, so its shoots stand nearly square to the limb.

**`caulineStemShare` is no cure.** It moves leaves from side shoots onto the limb: at 0.3 a ten-year hinoki goes from 4,615 to 11,768 shoots and at 0.6 its limbs are bottle brushes, with some ends still bare.

**The likely cause to build:** the bud at the end of a living limb grows on as a shoot along the limb's own way, starting at the limb's own thickness, and takes its leaf from what the internode's side shoots now share. It is neither a new organ nor a count. It would change every shipped tree, so it needs its own spec, and #541 should come first, since that decides the shoot's length and thickness. The trunk's top should be asked the same question; it was not measured apart.

## How thick the ends are, and why

Measured across, in mm, all living limb ends at 40 years; #541's head gives the same to 0.1 mm.

| | middle | one in ten over | thickest | its shoots |
|---|---|---|---|---|
| Norway spruce | 2.2 | 3.7 | 15.4 | 2.6 |
| Scots pine | 2.2 | 3.7 | 8.2 | 2.6 |
| European beech | 6.1 | 7.5 | 17.5 | 7.0 |
| silver birch | 4.1 | 7.8 | 28.9 | 5.8 |
| hinoki (hand fit) | 2.2 | 2.2 | 8.9 | 1.8 |
| sugi (hand fit) | 2.2 | 2.2 | 12.3 | 1.8 |
| red cedar (hand fit) | 2.3 | 3.2 | 15.0 | 2.9 |

**This corrects an earlier figure of mine.** "5 to 6 mm" was read from the few stoutest ends. On conifers the middle one is 2.2 mm. The stout ones are few, and they are what the eye finds, because they reach farthest out.

**The rule.** The last piece of a limb gets its thickness as any other does, from the leaves it feeds and the load it carries. It narrows to its tip by 28 %, to no less than 2 mm across (`tip_radius` in `grow/rings.rs`). A strong end that feeds many side shoots is therefore a stout peg. In a real tree that wood would go on narrowing through a shoot of its own.

**Real tips: no good source found.** Only one number could be read: a hinoki twig of 2 mm, in a photograph's caption (Gymnosperm Database, https://www.conifers.org/cu/Chamaecyparis_obtusa.php, one tree). Mäkelä and others 2019 (Tree Physiology 39:1995) measured shoot diameters of Scots pine and Norway spruce; two sites holding it refused the download. The database's pages for Norway spruce, Scots pine and red cedar give no twig width.

**On the shipped trees** a shoot at each living end would add at most 2,003 to the spruce of 40 years, 870 to the pine, 339 to the beech and 208 to the birch, one an end. The side shoots there would give up as much leaf. Every shipped tree with limbs would change its bytes; the date palm has none. The look and the cost are not measured.
