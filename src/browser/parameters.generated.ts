// Generated from the parameter catalogue (crates/telperion-core/src/catalogue.rs)
// by `the_browser_reads_the_catalogue` in crates/telperion-core/tests/parameter_reference.rs;
// run it with TELPERION_WRITE_REFERENCE=1 to rewrite this file. Do not edit.

/** A family: every wire row, under the meaning the catalogue gives it. */
export interface Family {
  /** The specimen's age in years: the engine grows the family's species for this many years, so the tree is the one it is at that age (fn-198). A whole number of years. */
  age: number;
  skeleton: {
    /** The specimen: every stage keys its random stream by it, so another seed draws another tree of the same family. */
    seed: number;
    bias: {
      supernatural: {
        /** Whether the supernatural field bends the wood. Off, the bias reads the amplitude, wavelength and spiral as zero. */
        enabled: boolean;
        /** How far a branch may wander from a straight course, as a share of the tree's height. Raising it makes the wood wind and stray more. At zero the wood holds a straight course and the spiral rate does nothing, and any rise starts the wander. */
        writheAmplitude: number;
        /** How long each of those wanders runs, as a share of the height. Raising it gives fewer, lazier bends; lowering it gives tighter kinks. */
        writheWavelength: number;
        /** How many full turns the wander winds around the trunk over the tree's height. Raising it tightens the spiral. At zero the wander winds around nothing, and any rise starts the spiral. */
        spiralRate: number;
        /** The ceiling on how hard the wander may pull in any one step, so the other writhe rows cannot bend the wood arbitrarily. */
        maxWritheMagnitude: number;
      };
    };
    twigs: {
      twig: {
        /** The leaf box's reach where foliage sits on twigs, as the thickness of the wood a leaf station is seated on, in metres; the engine sizes the grown wood itself (fn-198). */
        diameter: number;
        /** Metres between the joints of a shoot in the middle of a year's growth, where its leaves stand and leave their scars. Raising it spaces them further apart; short of 3 mm a shoot shows none. */
        internodeLength: number;
        /** How many leaf stations sit at each joint, each turned its own share of a full turn around the shoot. Raising it crowds more leaves onto the same joints. */
        stationsPerInternode: number;
      };
    };
  };
  radii: {
    /** The leaf box's reach where foliage sits on slender wood, as a trunk radius at the ground that is a share of the tree's height; the engine sizes the grown wood itself (fn-198). */
    trunkRadius: number;
  };
  surface: {
    /** How many sides each piece of wood is drawn with. Raising it makes the wood rounder and smoother, and costs triangles. */
    radialSegments: number;
    /** Organic cambial fluting forms musclewood ridges like sinew along mature trunks and major boughs. Thickened ridges follow vascular strands from root sectors toward the scaffold branches they feed and fade above each fork. Zero leaves stems unfluted. Slender wood and surface roots stay smooth. */
    cambialFluting: number;
    /** Natural helical spiral grain and twisted trunk vascular flow along the wood, in normalized turns over the tree's height (negative left-handed, positive right-handed; ±1 reaches ±2 full turns). Zero leaves grain straight. Grain twists the bark and bends vascular strands between their anchors. */
    spiralGrain: number;
    /** How much wider the trunk is where it meets the ground, as a multiple of its own radius. Raising it gives a broader buttress. */
    flareRadius: number;
    /** How far up the trunk that flare reaches, as a share of the height. Raising it carries the swelling further up the bole. */
    flareFalloff: number;
    /** How deep the trunk's base is sunk below the ground, as a share of the height. Raising it buries more of the flare. */
    flareDepth: number;
    /** How deeply a child branch is set into its parent at a fork. Raising it sinks the junction further in, so the two read as one piece of wood rather than two tubes meeting. */
    forkSocket: number;
    /** Fraction of the parent's inscribed radius available for a socket. */
    socketContainment: number;
    /** How much wood thickens at a fork. Raising it leaves a more pronounced collar where a branch leaves its parent. */
    forkSwell: number;
  };
  canopy: {
    /** Wood at or below this fraction of the root radius bears foliage of its own, beside whatever the twig layer marks. Zero leaves the twigs alone with it; without a twig layer it is what selects the terminal shoots. */
    shootRadius: number;
    /** Metres between leaves along a shoot, as a share of the tree's height. Raising it spreads the leaves further apart, so the crown carries fewer of them. @deprecated */
    spacing: number;
    /** How many extra leaves are gathered at the end of a shoot that has no twig layer. Raising it packs a denser tuft at the tip. @deprecated */
    clump: number;
    /** How far back from the tip that tuft is scattered, as a share of the shoot's length. Raising it spreads the tuft further down the shoot. @deprecated */
    clumpSpan: number;
    /** How far a leaf turns away from the trunk. Raising it points the leaves outward, away from the tree's axis. */
    outward: number;
    /** How far a leaf turns toward the sky, against a radial of length 1. Raising it tips the leaves up; at -1 a level leaf points half down, at -4 it hangs. */
    upward: number;
    /** Lean along the shoot, as a fraction of the radial off the wood. */
    forwardLean: number;
    /** Further lean along the shoot on radials that face upward. */
    leanRise: number;
    /** The station sits on the shoot axis at 0 and on the wood's own contact surface at 1; the surface is built whenever it is positive. */
    surfaceContact: number;
    /** The degrees a leaf may be turned at random from where it was placed. Raising it leaves the crown less combed. */
    scatter: number;
    /** The size every leaf is drawn at, as a multiple of the element's own dimensions. Raising it enlarges every leaf. */
    size: number;
    /** How far leaf size varies leaf to leaf, as a share of that size. Raising it mixes larger and smaller leaves more widely. */
    sizeVariation: number;
    /** How far into each limb system the gap between it and its neighbours reaches, as a share of the way from their shared boundary to the system's centre: each limb system then keeps a rounded leaf mass of its own. Zero, the neutral, thins nothing. */
    limbClumping: number;
    /** How deep a lateral may be and still start a limb system of its own. Raising it parts the crown into more and smaller leaf masses; it does nothing until `limb_clumping` is above zero. */
    clumpSystemOrder: number;
    /** Nearest neighbours and cell crossings in the clumping approximation. */
    clumpNeighbours: number;
    /** Propensity for vigorous living branch tips to retain a rosette, its dead fronds and leaf bases. At zero only stem apices qualify. */
    branchRosette: number;
    /** Fronds the rosette bears at each eligible apex. At zero no rosette stands. A fraction is split by a keyed draw at each apex, which bears the whole count either side of it (fn-277). */
    rosetteFronds: number;
    /** The share of leaf-bearing wood that bears its leaves along it, cauline foliage as against a crown's alone: each run of leaf-bearing wood and each short shoot keeps its leaves by a keyed draw at this share. One, every one bears; at zero none does, as a palm bears its leaves only in its crown (fn-277). */
    cauline: number;
    /** The degrees each successive frond is turned about the apex. */
    rosetteDivergence: number;
    /** Degrees from the axis the youngest frond stands: 0 upright, 90 level, 180 hanging. */
    rosettePitch: number;
    /** How many degrees further than the youngest the oldest frond leans, so the crown opens from a spike to a skirt. */
    rosettePitchSpread: number;
    /** Metres below the apex the frond insertions are spread down the axis. At zero every frond leaves one point. */
    rosetteDepth: number;
    /** Leaflets one placement carries along its rachis. One is the single blade every family drew. A fraction is split by a keyed draw at each placement (fn-277). A grown shoot's leaf, one element shared by every spray, takes one of the two whole numbers at the fraction's own area, and so does a frond whose leaflets stay joined (`leaflet_join`), one element too. */
    leafletCount: number;
    /** Metres of rachis the leaflets are strung along. At zero the placement is one blade whatever the count says. A placement on wood draws no rachis, so there its leaflets stand at its point as one tuft (fn-309). A grown shoot's own compound leaf draws it, straight on from its petiole's end (palmate-compound-and-fan-fronds R13). */
    rachisLength: number;
    /** The degrees a leaflet leaves its rachis. */
    leafletPitch: number;
    /** How far the rachis bends out of the straight line from its station, as a share of its length. Positive arches up, negative droops. */
    rachisArch: number;
    /** Whether a single leaflet closes the rachis's end, blended 0 to 1: the last leaflet turns from standing off the rachis to lying along it. */
    terminalLeaflet: number;
    /** The share of a frond's stalk below its first leaflet. The stalk grows this stretch before it lays a leaflet, and the leaflets share what is left, each at its own angle: where a fan gathers them (`leafletFanSpread`) it turns them too. At zero they begin at the stalk's foot. */
    petioleShare: number;
    /** How far a placement's leaflets are gathered from along its rachis to its end, the hastula: at zero the pinnate leaf, each leaflet at its own station; rising, the leaflet-bearing span shortens toward the rachis's end and each leaflet turns toward its place in the fan (`leafletFanArc`), through the costapalmate leaf; at one every leaflet leaves the one point, the palmate leaf, and what was rachis is all petiole. */
    leafletFanSpread: number;
    /** The degrees the gathered leaflets fan across about the rachis's end, evenly and centred on the rachis's own direction there: half a turn is a palmate hand, most of a turn a fan palm's blade. */
    leafletFanArc: number;
    /** The share of its size a compound leaf's basal pair of leaflets gives up: each pair toward the tip gives up evenly less and the last leaflet of an odd count none, so the leaf's outline narrows to its base as a horse chestnut's hand and a fan palm's outer segments do. The basal pair keeps at least a tenth of its size, so every leaflet stays a drawn blade. */
    leafletTaper: number;
    /** How much of its blades an axis's young tip needs to reach full strength, from the first on. `leaflet_taper` acts over that span only: at one the leaflets lengthen all the way to the leaf's tip, at a sixth over the lowest few pairs. The longest pair follows from this rise and `leaflet_decline`'s loss. Leaflets divided again (`pinna_continuation`) bear their own small blades by both. */
    leafletEstablishment: number;
    /** How much of its strength an axis's tip has lost by its end, by the square of the way there, so the last leaflets are the smallest. A fern's frond runs to nearly nothing (0.95); a date palm's top leaflets keep about half the middle ones' length (0.54 to 0.68 over three cultivars). At zero the tip never tires. */
    leafletDecline: number;
    /** How far an axis's own growth weakens with the blades it lays (`leafletDecline`), so that the stalk between two leaflets shortens toward the tip as the leaflets do and they stand as close there as below. A leaflet that divides again lays its small blades so too. At zero they stand evenly, however small they grow. */
    rachisDecline: number;
    /** How strongly a compound leaflet continues to bear smaller blades along its midrib. At zero the leaflet remains undivided. The small blades are the element's own outline, blunt or pointed, with its teeth, and their number follows from its length over its width. A frond divides by one law again and again: past one the small blades are cut into lobes in their turn, and at two these all but reach the blade's own midrib. */
    pinnaContinuation: number;
    /** How far neighbouring segments of a divided leaf stay joined, as a share of their length from the base. A palm's blade grows as one folded sheet and comes apart along its folds from the margin inward; this is the share that never does, so the published depth of the split is one less it: a blade "split about half its length" is 0.5, one divided three quarters of the way 0.25. Fan palms run from nearly free segments (Trachycarpus fortunei, 0.25) through 0.5 (Washingtonia) to about 0.67 (the centre of an adult W. robusta blade; Prigge and Gibson, UCLA). At zero every segment is its own blade. Above it a rosette's leaf is one placement of one closed surface, folded at every rib and seam as deep as the segment's own section; its light is still read segment by segment, and its whole blade keeps its shape in every view. Between 0 and 0.1 the margin's teeth and lobes fade out, and a frond made while the crown establishes is the mature blade drawn smaller, a simplification. Where the leaflets divide again (`pinna_continuation`) it joins their small blades instead, one order down, and the leaflets stay free. Its web closes however short it is, and at full division a leaflet is one sheet that keeps its shape. */
    leafletJoin: number;
    /** Metres across a frond's rachis where it leaves the stem (fn-283): each frond whose leaflets string along a rachis hangs it as wood through its leaflet stations, at this width scaled by the frond's size and tapering to its tip. At zero no rachis is drawn. */
    rachisWidth: number;
    /** Bases of shed fronds the stem keeps below its crown, clothing the trunk. At zero the trunk is bare and the bark is what it always was; any rise carries the crown's own spiral down it. */
    leafBases: number;
    /** Metres a retained base stands out from the bark. At zero no base is drawn whatever the count says. */
    leafBaseLength: number;
    /** How thick a base is where it leaves the bark, as a share of the stem's own radius there. Raising it leaves a broader boot. */
    leafBaseRadius: number;
    /** Degrees from the stem's axis a base points: 0 flat against the trunk, 90 square out of it, 180 turned back down. */
    leafBasePitch: number;
    /** How far the lowest and oldest base is worn back against the newest, in both its length and its girth. At zero every base stands full down the whole trunk, and any rise wears the foot away. */
    leafBaseWeathering: number;
    /** The share of a stem below its crown that is under loose fibre. A tree fern's stem sends roots down its own outside, and a palm's dead leaf leaves the woven fibre of its sheath; either stands loose of the bark and breaks the trunk's outline. At zero the stem sheds all it makes, as a coconut palm does. */
    stemFibre: number;
    /** Metres one fibre grows to. A long one hangs straight down by its own weight, a short one lies at the angle it was woven or grew at. */
    stemFibreLength: number;
    /** The share of its fibre a stem has lost by its foot, where it has stood longest. Roots live on and none is lost; a dead leaf's sheath rots and falls. */
    stemFibreWear: number;
    /** How broad a retained base is across the trunk, as a share of the cell the crown's spiral gives it on the bark: at 1 every base meets its neighbours edge to edge whatever the count and the trunk's girth, below it the bark shows between them and above it they crowd into each other. At zero the base is the round peg the radius row sizes; as the width rises it turns into its cell by degree, and is all cell once that is half as broad as the peg, at 1 at the latest. */
    leafBaseWidth: number;
    /** How flat-sided a lattice base is drawn: 0 the ellipse through its cell's corners, 1 the cell itself, a diamond with flat faces that meets each neighbour along a straight edge and is cut square at its outer end. At zero the section stays round, and at no width it reads nothing. */
    leafBaseFlatness: number;
    /** Leaflets at a frond's base borne as spines rather than blades. At zero the frond carries blades all the way down; any rise hardens that many of them. */
    acanthophylls: number;
    /** The share of a leaflet's own size a spine is drawn at. At zero no spine is drawn whatever the count says. */
    acanthophyllLength: number;
    /** The degrees a spine leaves the rachis, in place of the leaflet's own pitch. */
    acanthophyllPitch: number;
    /** Dead fronds a rosette keeps below its living crown, continuing the crown's own spiral down the stem. At zero no frond is kept and the crown ends at its oldest living frond; any rise hangs that many. */
    skirtFronds: number;
    /** Degrees from the axis a dead frond hangs: 0 upright, 90 level, 180 collapsed straight down against the stem. Where its stalk gives way (`skirtWilt`) it leaves the stem at this angle and hangs lower. */
    skirtPitch: number;
    /** A dead frond's length as a share of a living one's, rachis and leaflets alike. At zero no dead frond is drawn whatever the count says. */
    skirtLength: number;
    /** How fast a dead frond's stalk loses its stiffness: the times it falls to a third or so (1/e) in one life of a living frond. The stalk then bends under what it carries (`frondSag`) more and more, from its tip down to its foot, until it hangs beside the stem. So each dead frond hangs as low as the time since it died has let it. At zero a dead stalk stays as stiff as it was. */
    skirtWilt: number;
    /** The years a living frond lives (fn-270 R5b): a rosette makes its living crown's count over that many years, its fronds aged by their place on the spiral, this year's emerging over its stem's elongation and unfolding by its expansion, the oldest passing into the skirt and out of it as new ones emerge above. At zero the crown makes none and stands as it is all year. */
    frondLife: number;
    /** The years a rosette's crown takes to make a mature frond (fn-275 R2, R2a): a frond is made at a share of its size set by the crown's age when it was made, along the logistic course from `frondEarlyShare` to whole over these years, and keeps it for its life; the stem the rosette crowns widens by the same course and waits at the ground until the crown is established. At zero every frond is made whole and the stem rises from its first year. */
    frondEstablishment: number;
    /** The share of a mature frond's size a crown's first frond is made at while it establishes, and of its stem's girth where the stem was first laid (fn-275 R2, R2a). */
    frondEarlyShare: number;
    /** How far the fronds of a crown differ in vigour, each by one draw from its own key: a strong one is that share longer in all its parts and stands that share steeper, a weak one is shorter and leans further out. At zero every frond is the crown's mean. */
    frondVariation: number;
    /** How far into the soil a rosette's stem has been drawn, as the roots of a ground fern draw its rhizome: the stem stands that much lower than it grew. A frond of a crown below the soil starts upright and has turned to its lean by the time it is out, so each leaves the ground a little apart from the rest. At zero the stem stands where it grew. */
    stemBurial: number;
    /** How far the weight of a frond's blade bends its stalk: the weight times the length squared, over the stalk's stiffness at its foot. The stalk is stiffest there and thins to its tip, so it rises, arches over and hangs at the end, and a frond that leans far bends more than one that stands. It is the same for a large and a small frond of one build. A frond joined into one blade (`leafletJoin`) stays stiff. At zero the stalk holds its arch. */
    frondSag: number;
    /** How unevenly a frond's stalk grows: the most any stretch of it turns to one side, up or down and about itself, in radians over a whole length. Each frond draws its own from its own key, so its stalk winds and its blade shows its top, its edge and its underside. A frond joined into one blade (`leafletJoin`) grows straight. At zero every stalk does. */
    frondWander: number;
    /** How far askew the cells of a frond's stalk grow: the most any stretch of it twists about its own length, in radians over a whole length. Cells that run aslant round the stalk twist it as they lengthen. Each frond draws from its own key which way and how far, a stretch at a time, so few twist by the whole of it. The twist bends no stalk by itself; it turns the blade, and with it the side an arch or uneven growth (`frondWander`) bends toward. A frond joined into one blade (`leafletJoin`) grows untwisted. At zero the row adds no twist of its own; uneven growth still turns a stalk. */
    frondTwist: number;
    /** The share of its life a frond spends unrolling. A fern makes its frond rolled up, the tip inmost, and opens it from the foot: what is still rolled is short and its leaflets small, and both grow to their size as they open. So a crown has as many curled young fronds in its middle as it makes in that time. A frond joined into one blade (`leafletJoin`) is made open, and at zero every frond is. */
    frondUnrolling: number;
    /** The share of its lowest leaflets a frond has lost by the end of its life. They die singly, the first grown first: a young frond has them all, an old one is brown and gapped toward its foot. Of those that died half still hang withered and half have fallen. A frond joined into one blade (`leafletJoin`) loses none. A dead frond goes on losing them, all alike and faster, until a bare stalk hangs (`skirtFronds`). At zero every leaflet lives as long as its frond and stays on it. */
    leafletLoss: number;
    /** Flattens shoot foliage orientation and placement from 3D radial scatter (0, dormant) into planar, overlapping, forward-imbricated conifer branchlet sprays hugging the lateral shoot plane (1). A shoot of scales or awls forks all round at 0 and flat at 1. */
    sprayFlatten: number;
    /** How readily the side buds of a forked shoot open, as the share of them that do. Those near the tip open first, and those on the shoot itself before those on its branches, so with fewer open a shoot is a few long cords with air between them. A bud that opens grows its branch out by degree. Every bud opens at one, and at zero the shoot is a single cord. */
    sideBudBreak: number;
    /** Opposite-decussate leaf pairing share along leaf-bearing shoots (0 alternate/spiral, 1 opposite 180-degree pairs rotating 90 degrees at each successive station while conserving modeled optical leaf area); dormant at zero. */
    oppositeLeaves: number;
    /** Expansion of short leafy shoots in the axils of primary leaves. */
    axillaryFlush: number;
    /** Share of active shoot growth at free leafy tips. Rising values taper fine terminal wood and tuck smaller emerging leaves along the axis. */
    apicalTuft: number;
    /** Fraction of grown height over which shoots shed basal foliage. The lowest fifth is bare. Retention and leaf size rise toward the top of the zone. Zero preserves every station. */
    basalShedding: number;
    /** Share of foliage retained directly on young stems as lateral twigs recede. */
    caulineStemShare: number;
    /** Outward opening of mature needles while new needles cup the shoot tip. */
    leafSplay: number;
    /** Hard total budget. Exceeding it returns an error, never partial foliage. */
    maxInstances: number;
  };
  element: {
    /** Metres of petiole or woody peg below the blade, excluded from unit dimensions. Every element carries one. */
    connectorLength: number;
    /** Blade/needle longitudinal extent, excluding connector, in metres. */
    length: number;
    /** The greatest width of the blade's outline in metres, across the midrib. A coarse mesh is drawn a little wider, so that it covers what the outline does. Raising it makes every leaf broader. */
    width: number;
    /** Where the blade is widest, as a share of the way from its base to its tip. Raising it carries the widest point toward the tip. */
    widestAt: number;
    /** How fast the blade fills out above its stalk. Raising it draws the base in, so the leaf reads wedge-shaped rather than rounded. */
    baseFullness: number;
    /** How fast the blade narrows toward its point. Raising it draws the tip out into a sharper point. */
    tipSharpness: number;
    /** How far the blade's margins lift out of its own plane, as a share of the half-width there. Raising it dishes the leaf more deeply along the midrib. */
    cup: number;
    /** Outer margin curvature. Negative rolls under, positive turns inward above. */
    marginRoll: number;
    /** How far the blade bends along its length, as a share of its length at the tip. Raising it curls the tip further out of the plane its base stands in. */
    curl: number;
    /** Lobes along each margin; 0 is an entire margin. The most is what the mask still draws: 16 texels a lobe. */
    lobeCount: number;
    /** How far each sinus cuts toward the midrib, 0 to 1, and how deep the gaps between the main veins are where `palmate` spreads them. At zero the blade is whole, whatever the lobe count says; at one the main veins stand as separate rays. */
    lobeDepth: number;
    /** How blunt the lobes end, the rays of a palmate leaf and the lobes along a midrib alike: 0 pointed, as a red oak's, 1 round, as a white oak's or a fig's. */
    lobeBluntness: number;
    /** How much of the blade's length lies behind the end of its stalk, in two lobes with a notch between them, as a lime's or a redbud's: its margin went on growing back past the stalk. At zero the blade begins where the stalk ends. */
    cordation: number;
    /** How much of the blade's length its tip runs out in a narrow point, as a sacred fig's or a lime's: the tip went on growing after the blade beside it had stopped. It has no teeth. At zero the blade closes as `tipSharpness` says. */
    acumination: number;
    /** How far the blade is laid out about main veins that leave the stalk together, instead of along one midrib. `mainVeins` counts them and `lobeDepth` cuts between them. */
    palmate: number;
    /** The main veins that leave the stalk together, the middle one with them. Between two odd counts the last pair is part grown. They stand closer the more there are. */
    mainVeins: number;
    /** Tooth depth as a fraction of the local margin allowance. */
    serrationDepth: number;
    /** Teeth along one margin, dormant at zero. */
    serrationCount: number;
    /** Flat blade at 0, four-sided shaft at 1, or its open lower half on a blade of two columns. */
    sectionRoundness: number;
    /** Morphs a free blade or needle into a broad-based, keeled, forward-appressed imbricate conifer scale or awl (0 dormant, 0.5 keeled awl, 1 tightly appressed overlapping scale with zero bare petiole gap). A shoot whose leaves close on it forks, fully from 0.25, where they are short enough to clothe a branch of it and its side buds open (`sideBudBreak`). */
    scaleAppress: number;
    /** Sections along the blade. More sections smooth the carrier's curvature and increase the number of triangles per leaf. */
    axialSegments: number;
    /** How many columns the blade is built from across its width. Raising it draws the section and the margins more smoothly, at more triangles per leaf. On a round needle two columns draw an open half shaft, its two sides and the keel below them; four or more close it all the way round. */
    crossSegments: number;
    /** A flat two-triangle card in place of the modelled blade: no outline, no cup or curl, no sections and no connector. */
    card: boolean;
  };
  material: {
    /** Linear red reflectance of ripe skin. */
    fruitRed: number;
    /** Linear green reflectance of ripe skin. */
    fruitGreen: number;
    /** Linear blue reflectance of ripe skin. */
    fruitBlue: number;
    /** Ripe cuticle roughness from glossy to matte. */
    fruitRoughness: number;
    /** The bark's own colour, a linear reflectance per channel, not a display (sRGB) value; every colour row is on this one scale (see the reference's header). Shipped barks run 0.017 (the beech's blue) to 0.78 (the birch's white). Raising a channel pushes mature bark toward that colour. */
    barkRed: number;
    /** The green channel of `bark_red`. */
    barkGreen: number;
    /** The blue channel of `bark_red`. */
    barkBlue: number;
    /** How diffuse the bark is: 0 is a mirror, 1 is chalk. */
    barkRoughness: number;
    /** The young wood's own colour, a linear reflectance per channel on the bark's scale, before its bark has formed. Wood thinner than `shoot_radius` takes it, and gives it up to the bark colour on a smoothstep of its radius by twice that; zero means no wood is young. */
    shootRed: number;
    /** The green channel of `shoot_red`. */
    shootGreen: number;
    /** The blue channel of `shoot_red`. */
    shootBlue: number;
    /** Metres. The radius below which wood is young. */
    shootRadius: number;
    /** The old bark's own colour, the one thick or lower-bole wood takes. Wood takes it over the bark colour on a smoothstep of its radius from `mature_radius` to that plus `mature_span`, and yields it back to the upper bark colour over height from `upper_bark_height` to that plus `upper_bark_span`. */
    matureRed: number;
    /** The green channel of `mature_red`. */
    matureGreen: number;
    /** The blue channel of `mature_red`. */
    matureBlue: number;
    /** The furrow strength old bark takes in place of `furrow_strength`, over the same radius and height range as its colour: how deep it fissures. */
    matureFurrowStrength: number;
    /** Metres. The radius at which bark starts to turn old; zero leaves radius-based maturation off. */
    matureRadius: number;
    /** Metres. How much further the radius grows before the bark is wholly old; zero turns it at once. */
    matureSpan: number;
    /** Metres. The height above the tree's foot where lower-bole mature bark starts giving way to upper bark (`bark` colour and `furrowStrength`); zero disables height-graded bark maturation. */
    upperBarkHeight: number;
    /** Metres. How much higher along the trunk mature bark fades out over before wood takes the upper bark wholly; zero turns it at once. */
    upperBarkSpan: number;
    /** The colour of a leaf's upper face, a linear reflectance per channel, not a display (sRGB) value. A dark broadleaf face is a few hundredths (the beech 0.021/0.016/0.007, the oak 0.021/0.048/0.021); shipped faces run 0.007 to 0.19. Raising a channel pushes the sunlit face toward it. */
    leafFrontRed: number;
    /** The green channel of `leaf_front_red`. */
    leafFrontGreen: number;
    /** The blue channel of `leaf_front_red`. */
    leafFrontBlue: number;
    /** The colour of a leaf's underside, a linear reflectance per channel on the upper face's scale (shipped: 0.011 to 0.28), shown wherever the eye sees the back of a blade. Raising a channel pushes that face toward it. */
    leafBackRed: number;
    /** The green channel of `leaf_back_red`. */
    leafBackGreen: number;
    /** The blue channel of `leaf_back_red`. */
    leafBackBlue: number;
    /** The colour a leaf turns as it dies, a linear reflectance per channel on the leaf faces' scale, both faces alike: the dead fronds a rosette keeps below its living crown, and a leaf colouring in autumn before it falls (fn-270 R5c), which a tree drawn within its year moves toward. Raising a channel pushes either toward it. */
    leafDeadRed: number;
    /** The green channel of `leaf_dead_red`. */
    leafDeadGreen: number;
    /** The blue channel of `leaf_dead_red`. */
    leafDeadBlue: number;
    /** The colour of a petal's upper face, a linear albedo per channel, the same quantity as the leaf faces' and not a display (sRGB) value (fn-216, fn-234): the flowers' own, drawn by the leaf shader, and the colour the petal passes when lit from behind. A white petal is about 0.8 a channel and a gold one about 0.85/0.65/0.1. */
    bloomFrontRed: number;
    /** The green channel of `bloom_front_red`. */
    bloomFrontGreen: number;
    /** The blue channel of `bloom_front_red`. */
    bloomFrontBlue: number;
    /** The colour of a petal's underside, a linear albedo per channel as `bloom_front_red` is (fn-216): the flowers' own, drawn by the leaf shader. */
    bloomBackRed: number;
    /** The green channel of `bloom_back_red`. */
    bloomBackGreen: number;
    /** The blue channel of `bloom_back_red`. */
    bloomBackBlue: number;
    /** A floret's eye: the colour its petals turn toward at their base, a linear reflectance on the petals' scale, and the stamens' colour. */
    bloomEyeRed: number;
    /** The green channel of `bloom_eye_red`. */
    bloomEyeGreen: number;
    /** The blue channel of `bloom_eye_red`. */
    bloomEyeBlue: number;
    /** How far up each petal from its base the eye reaches, as a share of the petal's length. Zero is no eye: the petal and its stamens are the petal's colour. */
    bloomEyeShare: number;
    /** The colour of a flower's stalk, and of the stalk several flowers share, a linear reflectance per channel on the petals' scale. A fruit hangs from the same stalk, so it keeps the colour. */
    stalkRed: number;
    /** The green channel of `stalk_red`. */
    stalkGreen: number;
    /** The blue channel of `stalk_red`. */
    stalkBlue: number;
    /** The colour of the cup a stalk widens to under its flower, the calyx, a linear reflectance per channel as `stalk_red` is. */
    cupRed: number;
    /** The green channel of `cup_red`. */
    cupGreen: number;
    /** The blue channel of `cup_red`. */
    cupBlue: number;
    /** How far a flower's stalk and its cup have turned from young wood's colour (`shoot_red`) to their own. At zero both are the shoot's. */
    stalkShare: number;
    /** Individual differences in blade expansion and folding during growth. */
    leafFormVariation: number;
    /** Pigment variation with leaf maturation and exposure to open sky. */
    leafChromaVariation: number;
    /** The hue offsets one leaf may take, as a fraction of the colour circle. */
    hueRangeLow: number;
    /** The upper end of the hue offsets `hue_range_low` opens. */
    hueRangeHigh: number;
    /** The brightness offsets one leaf may take, about no change at all. */
    brightnessRangeLow: number;
    /** The upper end of the brightness offsets `brightness_range_low` opens. */
    brightnessRangeHigh: number;
    /** How far a leaf deep inside the crown is darkened towards a shaded mass. */
    interiorDarkening: number;
    /** Circumferential ridge spacing in metres; zero disables relief. */
    ridgeScale: number;
    /** Axial scale control in metres; spacing is bounded to 1.5–2 ridge widths. Larger ratios lengthen and deepen furrows; zero omits breaks. */
    plateScale: number;
    /** Furrow width and depth together; zero leaves tightly packed scales. */
    furrowStrength: number;
    /** Roughness variation about the base value, clamped to 0..1. */
    roughnessDetail: number;
    /** Secondary vein pairs per blade, continuously interpolated. */
    veinScale: number;
    /** How far the veins are lightened and the blade between them darkened. Raising it makes the venation read more sharply. */
    veinContrast: number;
    /** How brightly a backlit leaf glows with the light that came through it. Raising it lifts that glow. */
    transmissionStrength: number;
    /** Linear transmission tint, in 0..1 per channel. */
    transmissionRed: number;
    /** The green channel of `transmission_red`. */
    transmissionGreen: number;
    /** The blue channel of `transmission_red`. */
    transmissionBlue: number;
    /** Optical thickness: attenuation is exp(-thickness). */
    thickness: number;
    /** The tint carried by the floors of the bark's furrows, as an offset per channel, and how far it is laid over the bark colour there. */
    fissureRed: number;
    /** The green channel of `fissure_red`. */
    fissureGreen: number;
    /** The blue channel of `fissure_red`. */
    fissureBlue: number;
    /** How far `fissure_red`'s tint is laid over the bark colour in the furrows. */
    fissureStrength: number;
    /** The tint carried by the crests of the bark's ridges, as an offset per channel, and how far it is laid over the bark colour there. */
    crestRed: number;
    /** The green channel of `crest_red`. */
    crestGreen: number;
    /** The blue channel of `crest_red`. */
    crestBlue: number;
    /** How far `crest_red`'s tint is laid over the bark colour on the crests. */
    crestStrength: number;
    /** The size of the blotches in the bark's mottling, and how far they lighten and darken its colour. A scale of zero leaves none. */
    barkMottleScale: number;
    /** How far the blotches `bark_mottle_scale` sizes lighten and darken the bark. */
    barkMottleStrength: number;
    /** How far the hollows of the bark - furrow floors and the sockets where a limb joins - are darkened. Raising it sinks them deeper. */
    cavityStrength: number;
    /** The size of the blotches in a leaf's mottling, and how far they vary its colour. A scale of zero leaves none. */
    bladeMottleScale: number;
    /** How far the blotches `blade_mottle_scale` sizes vary a leaf's colour. */
    bladeMottleStrength: number;
    /** How wide a band along the leaf's edge takes the margin colour, as a share of the leaf set in leaf space, and what that colour is as an offset per channel. Raising the width broadens the rim around every leaf; a leaf under a pixel takes the band's area share. */
    marginWidth: number;
    /** The margin colour's red channel, as an offset; `margin_width` sets its band. */
    marginRed: number;
    /** The margin colour's green channel, as an offset; `margin_width` sets its band. */
    marginGreen: number;
    /** The margin colour's blue channel, as an offset; `margin_width` sets its band. */
    marginBlue: number;
    /** How tight the highlight on a leaf's upper face is. Raising it draws the glint into a smaller, glossier spot. */
    cuticleGloss: number;
    /** Density of the felted hairs on a leaf's lower epidermis. */
    leafBackPubescence: number;
    /** How much of the sky is withheld from bark and leaves the deeper they sit in the crown. Raising it darkens the crown's interior. */
    skyOcclusionStrength: number;
    /** Circumferential size of one bark plate in metres, before girth scales it. Zero leaves the field the ridges it has always been. */
    plateCellScale: number;
    /** How much longer a plate runs than it is wide: nought is as long as it is wide, one is twice as long. The furrows between the plates are spaced by it along the wood, on bark that peels and bark that does not. On bark without ridges it still spaces the fine texture. */
    plateStretch: number;
    /** How far a plate's face rises from its own edge towards its middle. At zero a plate's face lies flat, and any rise starts the doming. */
    plateDome: number;
    /** How far a plate's rim stands off the furrow it borders: the scale that lifts rather than the plate that sits flat. At zero a plate's rim lies flush with its furrow, and any rise starts the lift. */
    plateEdgeLift: number;
    /** How wide the flat floor of a furrow is cut, as a fraction of a plate's own width, so a bigger plate carries a wider furrow off one row. Zero leaves the hairline the network has always cut between two faces. */
    plateFurrowWidth: number;
    /** Blend from rounded plate edges to narrow chipped scales; independent of lichen/lenticel/peel. */
    plateEdgeShape: number;
    /** How much of its own a plate keeps: how proud it stands, how it leans, and the value and cast it holds against its neighbours. At zero every plate stands and reads exactly like its neighbours, and any rise starts the difference. */
    plateIdentity: number;
    /** How far a weathered face is greyed and tinted against a fresh furrow. At zero no face is weathered at all, and any rise starts the greying. */
    weatheringStrength: number;
    /** The tint a weathered face takes, as an offset per channel; how far it is laid on is `weathering_strength` above. */
    weatheringRed: number;
    /** The green channel of `weathering_red`. */
    weatheringGreen: number;
    /** The blue channel of `weathering_red`. */
    weatheringBlue: number;
    /** How far the side away from the sun and the foot of the trunk take a colour of their own - what damp growth would look like, not what it is. At zero the shaded side and the foot take no colour of their own, and any rise starts it. */
    orientationStrength: number;
    /** The tint that damp side takes, as an offset per channel; how far it is laid on is `orientation_strength` above. */
    orientationRed: number;
    /** The green channel of `orientation_red`. */
    orientationGreen: number;
    /** The blue channel of `orientation_red`. */
    orientationBlue: number;
    /** How far a furrow floor is darkened by its own crest standing between it and the sun. Zero leaves the sun on both sides of every furrow alike. */
    directionalOcclusion: number;
    /** How far the relief is given depth beyond the shaded normal. At zero the relief is given no depth beyond that normal, and any rise starts it. */
    depthStrength: number;
    /** How far a leaf is lit as part of its crown rather than as a lone card: its lighting normal bends from the blade's toward the crown's outward direction at its placement, so the sunward shell of the mass is lit whichever way its blades turn. Zero lights the blade alone. */
    canopyNormal: number;
    /** How far the leaf's sunlight wraps past the terminator, as a fraction of a right angle's cosine; a face square to the sun takes what it always took. Zero is the plain cosine. */
    lightWrap: number;
    /** The share of the blade's transmission that leaves it diffusely, as a thin leaf's does, rather than on the forward lobe toward the sun; the diffuse share also carries the sky through the blade. Zero is the lobe. */
    diffuseTransmission: number;
    /** The cuticle's reflectance of the sky at normal incidence, rising to the whole sky at grazing by Schlick's Fresnel; zero reflects no sky. */
    leafSheen: number;
    /** How strongly volumetric canopy sky occlusion darkens sheltered leaves - the sky over them, behind them and in their sheen - falling back to crown-radius attenuation on synthetic crowns without volumetric `sky_visibility`. Zero sees the sky through the mass. */
    crownShade: number;
    /** Smooth bark's lichen: the size in metres of the cells its patches are scattered over. Zero leaves no patch anywhere. */
    lichenScale: number;
    /** The share of those cells that hold a patch. */
    lichenCoverage: number;
    /** A patch's own colour, a linear reflectance like the bark's. */
    lichenRed: number;
    /** The green channel of `lichen_red`. */
    lichenGreen: number;
    /** The blue channel of `lichen_red`. */
    lichenBlue: number;
    /** How far a patch covers the bark with that colour. */
    lichenStrength: number;
    /** How readily moss grows on this bark where the plant lives: 0 is none (a dry, sunny site, or bark that sheds), 0.5 a light green foot, 1 a thick cover (a damp, shaded site). A family that does not state it has 0.5. Moss keeps to the lower trunk and thickens on its shaded side, on upward faces and in the valleys between roots. */
    barkMoss: number;
    /** Rows of lenticel dashes per metre along the wood. */
    lenticelDensity: number;
    /** The longest dash across the wood, in metres; the shortest is under half. */
    lenticelLength: number;
    /** How far a dash shows: its tint, and the shallow groove it cuts. */
    lenticelStrength: number;
    /** A dash's value against the bark it marks: -1 is black, 0 no change. */
    lenticelTint: number;
    /** How far the plate network's strips curl away: they stretch across the wood into bands, lift at their lower edge, and this share of them has peeled off to show the inner bark. What `bark_shedding` sheds takes the strips' place, as paper that lifts by this much; at zero the skin is not papery and it comes off in flakes. */
    peelCurl: number;
    /** The inner bark a peeled strip leaves showing, a linear reflectance like the bark's. */
    peelRed: number;
    /** The green channel of `peel_red`. */
    peelGreen: number;
    /** The blue channel of `peel_red`. */
    peelBlue: number;
    /** Linear red reflectance of exposed inner periderm/cork tissue along deep unweathered fissure walls and fresh cross-cracks. */
    innerBarkRed: number;
    /** Linear green reflectance of exposed inner periderm/cork tissue. */
    innerBarkGreen: number;
    /** Linear blue reflectance of exposed inner periderm/cork tissue. */
    innerBarkBlue: number;
    /** How strongly deep unweathered fissure walls and fresh cross-cracks expose inner periderm/cork tissue; zero leaves inner stratification dormant. */
    innerBarkExposure: number;
    /** The share of the outer bark that is sheets of long phloem fibre. Such bark tears along the grain as the stem swells and comes off in long flat strips that lift at an edge, where bark without it breaks into plates. It tears less the more the bark is a thin papery skin, with lenticels or peeling curls: that has no fibrous layer under it. */
    barkFibre: number;
    /** How readily the outer bark lets go where the stem has stretched it and it has aged. It comes off in whole flakes, each in a year of its own, and the older a bare patch is, the darker it is. A skin that curls (`peel_curl`) is shed as paper. Where furrows cut bark that sheds and does not curl, their walls show the thin layers the flakes come from. */
    barkShedding: number;
    /** Red reflectance of exposed bark during early oxidation. */
    peelEarlyRed: number;
    /** Green reflectance of exposed bark during early oxidation. */
    peelEarlyGreen: number;
    /** Blue reflectance of exposed bark during early oxidation. */
    peelEarlyBlue: number;
    /** Red reflectance of exposed bark during late oxidation. */
    peelLateRed: number;
    /** Green reflectance of exposed bark during late oxidation. */
    peelLateGreen: number;
    /** Blue reflectance of exposed bark during late oxidation. */
    peelLateBlue: number;
    /** How much of the sky and of what passes through the blade a leaf loses to the leaves of its own lobe standing over it, read from the crown's own placements rather than from one smooth ellipsoid: a lobe's face is lit and what hangs under it falls into its shade. Zero sees none of it. */
    lobeShade: number;
    /** What the bark mirrors of the sun at normal incidence, the foot of its one highlight by Schlick's Fresnel: 0.04 is a dielectric. What the highlight mirrors is taken from the diffuse; zero mirrors none. */
    barkReflectance: number;
    /** The same for the cuticle on the blade's front face; the highlight's width follows `cuticle_gloss`. */
    leafReflectance: number;
    /** A grain below the relief: the size in metres of its cells. Zero leaves the bark smooth between the relief's features. */
    barkGrainScale: number;
    /** How far the grain varies the bark's colour and tilts its normal. */
    barkGrainStrength: number;
    /** The blade's cell grain, in cells per blade length; zero is none. */
    bladeGrainScale: number;
    /** How far that grain varies the blade's colour and tilts its normal. */
    bladeGrainStrength: number;
    /** The living outer wood where a saw went through it, freshly cut. */
    sapwoodRed: number;
    /** The green channel of `sapwood_red`. */
    sapwoodGreen: number;
    /** The blue channel of `sapwood_red`. */
    sapwoodBlue: number;
    /** The dead inner wood, inside the sapwood the tree kept alive when it was cut. A species that forms no coloured heart has the sapwood's colour here. */
    heartwoodRed: number;
    /** The green channel of `heartwood_red`. */
    heartwoodGreen: number;
    /** The blue channel of `heartwood_red`. */
    heartwoodBlue: number;
    /** How much darker the wood a year ends with is than the rest of its ring. At zero the rings do not show. */
    latewoodDarkness: number;
    /** The share of each ring that is latewood. */
    latewoodShare: number;
    /** How far the wide vessels stand together where each ring begins: 0 in diffuse-porous wood and conifers, 1 in ring-porous wood. */
    ringPores: number;
    /** How plainly the rays show as pale lines from pith to bark. */
    woodRays: number;
    /** The pith's radius. */
    pithRadius: number;
    /** The living inner bark, which rings the wood on a fresh cut. */
    bastRed: number;
    /** The green channel of `bast_red`. */
    bastGreen: number;
    /** The blue channel of `bast_red`. */
    bastBlue: number;
    /** The bark's share of the radius on a cut. */
    cutBarkShare: number;
  };
  bloom: {
    /** Propensity for a leafy shoot to flower. Enabled age overrides take precedence. */
    flowering: number;
    /** How strongly flower buds develop in distal leaf axils instead of at shoot tips. A crown of fronds has no other place for them. */
    axillaryShare: number;
    /** Surviving buds on aging wood that can initiate flowers. */
    oldWoodFlowering: number;
    /** Propensity for an unspent side bud on young wood to open as a flower cluster, as a cherry flowers along last summer's shoots. */
    lateralFlowering: number;
    /** Propensity for a floret to retain its ovary after flowering. */
    fruitSet: number;
    /** Radial ovary expansion in petal lengths. */
    ovaryExpansion: number;
    /** Axial growth relative to radial ovary expansion. */
    axialExpansion: number;
    /** How much longer a fruit grows between its two ends once it is as wide as it gets, in its own half widths: a pod's length. The ends keep their shape and the sides between them run on. */
    ovaryElongation: number;
    /** How much less a fruit grows through its thickness than across, as a share: at zero it is round, at 0.9 a flat pod or an elm's seed. */
    ovaryFlattening: number;
    /** How far the margin of a fruit's wall grows out into a thin wing, in the fruit's own half widths. Zero grows none. */
    wing: number;
    /** Where round the fruit its wing grows most: 0 at the tip as an ash's, 90 at both sides, 180 at the stalk. */
    wingAt: number;
    /** How far round the fruit its wing reaches from there: a small share is a blade, one goes all the way round as an elm's. */
    wingSpread: number;
    /** How much less the wing grows on one side of the fruit than on the other: at one, on one side alone. */
    wingAsymmetry: number;
    /** Parts an ovary grows in: at two each makes a fruit of its own, joined at the stalk as a maple's keys. The fraction is the second one's size. */
    carpels: number;
    /** The degrees between an ovary's two parts: at zero they stand side by side, at 180 they point away from each other. */
    carpelSpread: number;
    /** How long a fruit takes to ripen once its flower fades, as a share of the time to the next year's flower: a cherry's 0.15, an apple's 0.4. */
    fruitRipening: number;
    /** How long a ripe fruit hangs, as a share of the same time. It begins to go halfway, and is gone when the next year's flower opens. */
    fruitHang: number;
    /** Annual phase at whole ages, from midwinter through summer at 0.5. */
    displayPhase: number;
    /** Annual phase when expanding leaves emerge from their buds. */
    budburst: number;
    /** Annual onset of chlorophyll breakdown. */
    senescence: number;
    /** Years from first autumn colour to complete leaf fall. */
    senescenceDuration: number;
    /** Propensity for exposed leaves to accumulate red autumn pigment. */
    anthocyanin: number;
    /** Advance from the display phase around the annual cycle. */
    seasonAdvance: number;
    /** Florets on one inflorescence. The fractional part is the last floret's size, so a walk across counts grows one in by degree. */
    florets: number;
    /** Metres of the inflorescence's axis the florets stand along: zero is a cluster at the node, a few centimetres a raceme or catkin. A Mexican fan palm's grows to 3.6 m and a California fan palm's to 5 m. */
    rachis: number;
    /** How much of the axis is bare before its first stalk, as a share: a date palm's fruit hangs clear of the crown at the end of it. */
    peduncle: number;
    /** How old a frond is when the cluster in its axil may flower, as a share of a frond's life; it opens in the next flowering window. The share may pass 1: below it the clusters stand among the living fronds, above it below them, as a royal palm's do. */
    axilDelay: number;
    /** How the axis turns from the bud's side as it grows: 1 hangs straight down, -1 stands up as a candle, 0 holds the side. */
    droop: number;
    /** Metres of stalk between the axis and each floret: a Mexican fan palm's longest side stalk is 1.8 m. */
    pedicel: number;
    /** A stalk's thickness in metres. Under the flower it widens to three times this, the cup its petals stand on. */
    pedicelWidth: number;
    /** How much shorter than `pedicel` the shortest stalk of a cluster may grow, as a share: each takes its own length between the two. */
    pedicelVariation: number;
    /** The degrees a floret's stalk leaves the axis: small packs a spike, ninety spreads a raceme, more fans a cluster back. */
    spread: number;
    /** How far each stalk of a cluster takes an angle of its own. At zero all leave at `spread`, as the spokes of a wheel. At one they fill the cone inside it, the first to open outermost, and lean apart until their petals stand clear of one another. */
    spreadVariation: number;
    /** How readily a side stalk of a flower cluster forks into smaller stalks before it flowers: a bud of little vigour grows from its stronger neighbour's stalk instead of from the axis, as in rowan, elder and mango. The cluster keeps its number of flowers; those on one stalk draw together. */
    stalkBranching: number;
    /** How much smaller the floret at the axis's tip is than the one at its base, as a share. */
    taper: number;
    /** Petals on a floret, turned evenly about it by the count. The fractional part is the last petal's size (host decision 4), so a walk across counts changes a flower by degree. */
    petals: number;
    /** The degrees a petal opens from the floret's axis: a bud near zero, an open blossom near ninety. */
    open: number;
    /** A petal's length in metres. */
    petalLength: number;
    /** A petal's greatest width in metres. */
    petalWidth: number;
    /** Where a petal is widest, as a share from its base to its tip. */
    petalWidest: number;
    /** How far a petal's margins lift out of its plane, as a share of its half-width: a cupped blossom. */
    petalCup: number;
    /** How far a petal bends along its length, as a share of its length at the tip: positive turns the tip out, away from the floret's axis, so a narrow-opened floret flares into a horn's mouth. */
    petalCurl: number;
    /** Depth of the central cleft between two rounded petal shoulders. At zero the petal ends in its original point. */
    petalNotch: number;
    /** Share of petal length whose margins grow together into a tube. */
    corollaFusion: number;
    /** How strongly upper lobes stand upright and lower lobes spread. */
    bilateralSymmetry: number;
    /** Relative growth of the lower lip, weighted by bilateral symmetry. */
    lowerLipScale: number;
    /** Stamens in a floret, a ring of filaments standing up inside its petals. The fractional part is the last stamen's size, so a walk across counts grows one in by degree; zero is none. */
    stamens: number;
    /** A stamen's length in metres, from the floret's centre. */
    stamenLength: number;
    /** A stamen's width in metres. */
    stamenWidth: number;
    /** The share of a flower's stamens that have grown into petals, as in the double flowers of gardens. They leave the stamens' ring and stand in rings of their own inside the first petals, each smaller and more upright than the one round it. */
    petalody: number;
    /** Share of its fruit's length a flower's inner petals stand along, in one spiral up its axis. At nought they all stand in one place. A cone's fruit is its thin core. Its radius is `petalLength` times `ovaryExpansion`: more than about half of `stamenLength`, and the core hides the scales. */
    axisGrowth: number;
    /** How long a flower's inner petals stay: up to one, for that share of the fruit's time, growing with it as a cone's scales do. They are then as large as `stamenLength` and `stamenWidth` say. Past one, the fruit itself stays that many years: it stands on the limbs' ends, for twigs are shed, on all of them from two years on. */
    persistence: number;
    /** How far a floret's size varies from one to the next, as a share. */
    scatter: number;
    /** Where in the year the flowering window opens, as a share of the year from its start. */
    opens: number;
    /** How long the window lasts, as a share of the year. A floret grows in and shrinks out inside it; zero flowers never. */
    lasts: number;
    /** The share of the window the florets' openings are spread over: zero opens every floret at once. */
    stagger: number;
  };
  supernatural: {
    /** Whether the legendary traits act. Off, the group reads as none: the scale is one, the reflectances zero and every override leaves its natural row as it is. */
    enabled: boolean;
    /** How many times its natural size the tree is drawn: every position and length of the grown wood, after the engine grew it at its natural size, so its topology is the natural tree's. Leaves and flowers keep their own size; the leaves keep their spacing along the wood. One is the natural tree. */
    scale: number;
    /** What a leaf's underside mirrors at normal incidence, as a metal does: the sun's glint and the sky's sheen off the back of the blade, tinted by the back tint, taken from the face's diffuse. Zero mirrors nothing and leaves the back as the natural leaf's. */
    backReflectance: number;
    /** The colour the underside mirrors in, a linear reflectance per channel: a metal's reflection is its colour. Silver is near white. */
    backRed: number;
    /** The green channel of `back_red`. */
    backGreen: number;
    /** The blue channel of `back_red`. */
    backBlue: number;
    /** What a leaf's margin band mirrors at normal incidence, on either face, tinted by the margin's colour: a metallic rim, taken from the band's diffuse. Zero mirrors nothing. */
    marginReflectance: number;
    /** How rough the back and the margin are as mirrors: low is a sharp glint, high a broad sheen. */
    roughness: number;
    light: {
      /** Red emission. */
      red: number;
      /** Green emission. */
      green: number;
      /** Blue emission. */
      blue: number;
      /** Peak floret radiance. */
      strength: number;
      /** Irradiance at the centre of the bloom. */
      reach: number;
      /** Airlight along a full diameter. */
      haze: number;
      /** Seconds per cycle, zero for steady light. */
      period: number;
      /** Cycle offset. */
      phase: number;
      /** Fraction lost at minimum. */
      depth: number;
      /** Sharpness of the raised cosine. */
      shape: number;
      /** Falling drops per floret. */
      drops: number;
      /** Speed toward the ground. */
      fallSpeed: number;
      /** Radius of a drop. */
      dropSize: number;
      /** Fraction of flower light caught by mirror backs and margins. */
      lustre: number;
      /** Concentrate flower emission in the throat, shading the petal tips. */
      throat: number;
    };
    material: {
      /** `/material/leafFrontRed` while the group is on; unset, the natural row. */
      leafFrontRed?: number;
      /** `/material/leafFrontGreen` while the group is on; unset, the natural row. */
      leafFrontGreen?: number;
      /** `/material/leafFrontBlue` while the group is on; unset, the natural row. */
      leafFrontBlue?: number;
      /** `/material/leafBackRed` while the group is on; unset, the natural row. */
      leafBackRed?: number;
      /** `/material/leafBackGreen` while the group is on; unset, the natural row. */
      leafBackGreen?: number;
      /** `/material/leafBackBlue` while the group is on; unset, the natural row. */
      leafBackBlue?: number;
      /** `/material/marginRed` while the group is on; unset, the natural row. */
      marginRed?: number;
      /** `/material/marginGreen` while the group is on; unset, the natural row. */
      marginGreen?: number;
      /** `/material/marginBlue` while the group is on; unset, the natural row. */
      marginBlue?: number;
    };
    bloom: {
      /** `/bloom/florets` while the group is on; unset, the natural row. */
      florets?: number;
      /** `/bloom/rachis` while the group is on; unset, the natural row. */
      rachis?: number;
      /** `/bloom/droop` while the group is on; unset, the natural row. */
      droop?: number;
      /** `/bloom/pedicel` while the group is on; unset, the natural row. */
      pedicel?: number;
      /** `/bloom/spread` while the group is on; unset, the natural row. */
      spread?: number;
      /** `/bloom/taper` while the group is on; unset, the natural row. */
      taper?: number;
      /** `/bloom/petals` while the group is on; unset, the natural row. */
      petals?: number;
      /** `/bloom/open` while the group is on; unset, the natural row. */
      open?: number;
      /** `/bloom/petalLength` while the group is on; unset, the natural row. */
      petalLength?: number;
      /** `/bloom/petalWidth` while the group is on; unset, the natural row. */
      petalWidth?: number;
      /** `/bloom/petalWidest` while the group is on; unset, the natural row. */
      petalWidest?: number;
      /** `/bloom/petalCup` while the group is on; unset, the natural row. */
      petalCup?: number;
      /** `/bloom/petalCurl` while the group is on; unset, the natural row. */
      petalCurl?: number;
      /** `/bloom/stamens` while the group is on; unset, the natural row. */
      stamens?: number;
      /** `/bloom/stamenLength` while the group is on; unset, the natural row. */
      stamenLength?: number;
      /** `/bloom/stamenWidth` while the group is on; unset, the natural row. */
      stamenWidth?: number;
      /** `/bloom/scatter` while the group is on; unset, the natural row. */
      scatter?: number;
      /** `/bloom/opens` while the group is on; unset, the natural row. */
      opens?: number;
      /** `/bloom/lasts` while the group is on; unset, the natural row. */
      lasts?: number;
      /** `/bloom/stagger` while the group is on; unset, the natural row. */
      stagger?: number;
    };
    canopy: {
      /** `/canopy/size` while the group is on; unset, the natural row. */
      size?: number;
    };
    flowering: {
      /** `/space/ages/0/flowering` while the group is on; unset, the natural share. */
      age0?: number;
      /** `/space/ages/1/flowering` while the group is on; unset, the natural share. */
      age1?: number;
      /** `/space/ages/2/flowering` while the group is on; unset, the natural share. */
      age2?: number;
      /** `/space/ages/3/flowering` while the group is on; unset, the natural share. */
      age3?: number;
      /** `/space/ages/4/flowering` while the group is on; unset, the natural share. */
      age4?: number;
      /** `/space/ages/5/flowering` while the group is on; unset, the natural share. */
      age5?: number;
      /** `/space/ages/6/flowering` while the group is on; unset, the natural share. */
      age6?: number;
      /** `/space/ages/7/flowering` while the group is on; unset, the natural share. */
      age7?: number;
      /** `/space/ages/8/flowering` while the group is on; unset, the natural share. */
      age8?: number;
      /** `/space/ages/9/flowering` while the group is on; unset, the natural share. */
      age9?: number;
      /** `/space/ages/10/flowering` while the group is on; unset, the natural share. */
      age10?: number;
      /** `/space/ages/11/flowering` while the group is on; unset, the natural share. */
      age11?: number;
      /** `/space/ages/12/flowering` while the group is on; unset, the natural share. */
      age12?: number;
      /** `/space/ages/13/flowering` while the group is on; unset, the natural share. */
      age13?: number;
      /** `/space/ages/14/flowering` while the group is on; unset, the natural share. */
      age14?: number;
    };
    internode: {
      /** `/space/ages/0/internode` while the group is on; unset, the natural internode length. */
      age0?: number;
      /** `/space/ages/1/internode` while the group is on; unset, the natural internode length. */
      age1?: number;
      /** `/space/ages/2/internode` while the group is on; unset, the natural internode length. */
      age2?: number;
      /** `/space/ages/3/internode` while the group is on; unset, the natural internode length. */
      age3?: number;
      /** `/space/ages/4/internode` while the group is on; unset, the natural internode length. */
      age4?: number;
      /** `/space/ages/5/internode` while the group is on; unset, the natural internode length. */
      age5?: number;
      /** `/space/ages/6/internode` while the group is on; unset, the natural internode length. */
      age6?: number;
      /** `/space/ages/7/internode` while the group is on; unset, the natural internode length. */
      age7?: number;
      /** `/space/ages/8/internode` while the group is on; unset, the natural internode length. */
      age8?: number;
      /** `/space/ages/9/internode` while the group is on; unset, the natural internode length. */
      age9?: number;
      /** `/space/ages/10/internode` while the group is on; unset, the natural internode length. */
      age10?: number;
      /** `/space/ages/11/internode` while the group is on; unset, the natural internode length. */
      age11?: number;
      /** `/space/ages/12/internode` while the group is on; unset, the natural internode length. */
      age12?: number;
      /** `/space/ages/13/internode` while the group is on; unset, the natural internode length. */
      age13?: number;
      /** `/space/ages/14/internode` while the group is on; unset, the natural internode length. */
      age14?: number;
    };
    primary: {
      /** `/space/ages/0/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age0?: number;
      /** `/space/ages/1/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age1?: number;
      /** `/space/ages/2/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age2?: number;
      /** `/space/ages/3/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age3?: number;
      /** `/space/ages/4/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age4?: number;
      /** `/space/ages/5/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age5?: number;
      /** `/space/ages/6/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age6?: number;
      /** `/space/ages/7/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age7?: number;
      /** `/space/ages/8/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age8?: number;
      /** `/space/ages/9/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age9?: number;
      /** `/space/ages/10/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age10?: number;
      /** `/space/ages/11/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age11?: number;
      /** `/space/ages/12/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age12?: number;
      /** `/space/ages/13/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age13?: number;
      /** `/space/ages/14/form/primary` while the group is on; unset, the natural primary radius a shoot extends at. */
      age14?: number;
    };
  };
  traits: {
    wood: {
      /** Oven-dry wood density. */
      rhoDry: number;
      /** Green living wood density used for gravity sag. */
      rhoGreen: number;
      /** Green wood modulus of elasticity. */
      moeGpa: number;
      /** Working bending stress limit driving mechanical girth reinforcement. */
      workingStressMpa: number;
      /** Dry-mass carbon fraction of wood. */
      carbonFraction: number;
      /** Construction respiration overhead fraction per unit tissue carbon. */
      growthResp: number;
      /** Annual sapwood maintenance respiration rate. */
      sapwoodResp: number;
      /** Non-structural carbon reserve capacity as a share of sapwood carbon. */
      nscCapFrac: number;
      /** Leaf-to-sapwood ratio at the lower height anchor. */
      leafPerSapwoodLo: number;
      /** Leaf-to-sapwood ratio at the upper height anchor. */
      leafPerSapwoodHi: number;
      /** Lower height anchor for leaf-to-sapwood interpolation. */
      rLsHLo: number;
      /** Upper height anchor for leaf-to-sapwood interpolation. */
      rLsHHi: number;
      /** Conducting sapwood ring lifespan at the young age anchor. */
      sapwoodRingsLo: number;
      /** Conducting sapwood ring lifespan at the old age anchor. */
      sapwoodRingsHi: number;
      /** Young age anchor for sapwood ring lifespan interpolation. */
      nSapYLo: number;
      /** Old age anchor for sapwood ring lifespan interpolation. */
      nSapYHi: number;
      /** Leaf carbon mass per unit leaf area. */
      lmaC: number;
      /** Wet leaf mass per unit leaf area used in gravity sag. */
      leafWetKgM2: number;
      /** Annual leaf dark respiration rate per unit leaf carbon. */
      leafDarkRespRate: number;
      /** Annual fine-root maintenance respiration rate. */
      frootMaintRate: number;
      /** Mean leaf/needle/frond lifespan in years (1 for deciduous, >1 evergreen). */
      leafYears: number;
      /** Maximum sunlit gross carbon assimilation per unit leaf area per year. */
      pMax: number;
      /** Michaelis-Menten half-saturation light level (shade tolerance). */
      lightHalf: number;
      /** Beer-Lambert canopy light extinction coefficient. */
      extinctionK: number;
      /** Fine-root carbon mass per unit leaf carbon mass. */
      fineRootRatio: number;
      /** Coarse-root carbon overhead per unit stem wood carbon. It bounds the volume of the drawn roots; at zero the tree has no wood for any root and stands without them. */
      coarseRootRatio: number;
      /** Water-storing parenchyma the cambium deposits each year, as cross-section per unit of the structural wood it lays down that year; dormant at zero. */
      storageParenchyma: number;
      /** How far along the water column the parenchyma deposit reaches: 0 holds it at the collar, 1 carries it up the stem and out along the scaffolds; dormant while storageParenchyma is zero. */
      storageFocus: number;
      /** Stiffness of a limb's green wood along the grain, as a share of its stem's (`moeGpa`): compression wood and young rings make a conifer's limbs a third as stiff. */
      limbMoeShare: number;
      /** How much further green wood gives over the years under a load than it does at once: 1 doubles the bend. */
      creepRatio: number;
      /** Difference in strain between the two sides of a new ring as its reaction wood matures, which turns wood that still widens back to the pitch it was laid at, and a stem upright; dormant at zero. */
      reactionStrain: number;
    };
    form: {
      /** Hydraulic potential height scale. */
      heightScale: number;
      /** Maximum annual structural shoot elongation length. */
      shootMaxM: number;
      /** Apical control suppressing lateral vigor relative to leaders. Over 0.55 a wall also holds side branches short; it is a rule, not a cause, and goes once the Norway spruce holds its width without it. */
      apicalControl: number;
      /** Expected lateral structural buds released per sunlit leader flush. */
      branchReadiness: number;
      /** Physiological age increment on branching to a daughter order. */
      paStepBranch: number;
      /** Annual physiological aging rate along committed flushes. */
      paAgingRate: number;
      /** Base lateral insertion angle off parent axis. */
      insertionRad: number;
      /** Change in insertion angle across physiological age. */
      insertionPaSlope: number;
      /** Target elevation angle of young lateral shoots. */
      lateralAngleTarget: number;
      /** Target elevation angle of high-PA distal shoots. */
      lateralPitchHi: number;
      /** Gravitropic steering strength on low-PA shoots. */
      tropism: number;
      /** Gravitropic steering strength on high-PA distal shoots. */
      tropismHi: number;
      /** Phototropic steering toward the light gradient and the open side of the sky. */
      phototropism: number;
      /** Stochastic angular wander rate on low-PA shoots. */
      wanderRadPerM: number;
      /** Stochastic angular wander rate on high-PA shoots. */
      wanderHi: number;
      /** Annual probability of terminal bud sympodial abortion. */
      sympodialAbort: number;
      /** Phyllotactic divergence angle between successive nodes. */
      phyllotaxisRad: number;
      /** Fractional position along parent flush where acrotonic laterals begin. */
      acrotonyStart: number;
      /** Radial whorl clustering on leaders (0 spiral, 1 conifer whorl). */
      whorlStrength: number;
      /** Horizontal flank planarity on side boughs (0 3D, 1 bilateral fan). */
      lateralPlanarity: number;
      /** Radial bough-tip upturn angle; dormant at zero. */
      boughUpturn: number;
      /** Half-saturation radius for bough-tip upturn. */
      upturnHalfM: number;
      /** Radial scaling of draw-time twig reach with distance from trunk. */
      twigRadialScale: number;
      /** How closely the tree grew up among neighbours: 0 in the open, 1 in a dense wood. The closer, the more of the light from the side is gone, so low limbs die and the trunk below the crown is bare. */
      neighbourCloseness: number;
      /** How tall the neighbours stand that `neighbourCloseness` sets round the tree, as a share of its own height, every year of its life. It describes the place and not the species: at 1 they reach the tree's own top, and a tree alone has none. The taller they are, the higher the light begins, so the higher the crown and the shorter the limbs under it. */
      neighbourHeight: number;
      /** Primary shoot radius (and columnar monocot stem radius when secondaryGrowth is 0). */
      primaryRadiusM: number;
      /** Cambial secondary thickening share (1 woody, 0 columnar monocot). */
      secondaryGrowth: number;
      /** Cauline fine-shoot share along wood (1 woody, 0 apical rosette only). */
      caulineFrac: number;
      /** Apical rosette leaf-area capacity at a living stem apex; dormant at zero. */
      rosetteLeafCap: number;
      /** Dormant epicormic bud stock per metre of structural stem. */
      budStockPerM: number;
      /** Annual exponential decay rate of dormant epicormic buds. */
      budDecayRate: number;
      /** Representative fine-shoot twig length. */
      fineShootLenM: number;
      /** What the leaves of one fine shoot cover: their area, one side, without what lies behind other leaves of the shoot. The crown is counted, shaded, fed and paid by it, and as many leaves are drawn as cover it. Of a palm it is one frond's whole leaf. */
      fineShootLeafM2: number;
      /** How far the shoots of vigorous axes hang under their own weight: raising it bends them down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy` works against it. Halved at 40% of primary diameter; read at low physiological age. */
      twigDroopLo: number;
      /** How far the shoots of old, slow axes hang under their own weight: raising it bends them down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy` works against it. Halved at 40% of primary diameter; read at high physiological age. */
      twigDroopHi: number;
      /** Legacy terminal reach multiplier relative to 0.85 m, applied to shoot vigour and leaf persistence. */
      twigReachM: number;
      /** Legacy bias around lateral planarity, neutral at 0.42. */
      twigPlagiotropy: number;
      /** Legacy multiplier on terminal phototropism, neutral at 0.55. */
      twigLightSeek: number;
      /** Legacy multiplier on terminal bud release, neutral at 0.82 and zero to suppress forks. */
      twigForkProb: number;
      /** Share of apical control a tree gives up toward lateral parity as its height nears apicalRelaxHeightM (or heightScale when zero); dormant at zero. */
      apicalRelax: number;
      /** Tree height at which apical relaxation completes; at zero, eases over heightScale. */
      apicalRelaxHeightM: number;
      /** Per-order attenuation of sympodial relay splitting above the trunk; dormant at zero. */
      sympodialOrderDecay: number;
      /** Opposite-decussate lateral branch pairing share (0 alternate/spiral, 1 paired 180-degree laterals with 90-degree decussate twist); dormant at zero. */
      oppositeBranching: number;
      /** Proximal collar bud release and reiterative basal multi-stem propensity (0 single-stem acrotonic trunk, 1 strong basal/coppice reiteration); dormant at zero. */
      basitony: number;
      /** Determinate flat-topped, umbrella, tabular, and candelabra crown arrest at release height (`apicalRelaxHeightM`, or `heightScale` when zero): arrests vertical central-leader elongation, releases stout radiating summit boughs, and flattens upper shoots into a horizontal umbrella canopy; dormant at zero. */
      crownArrest: number;
      /** Share of basal renewal supported by the root crown. Raise with basitony to spread independently rooted canes across the soil. */
      basalStoolSpread: number;
      /** Early lateral bud release on the seedling and basal canes. Shortens the first flush as more buds share its vigour. Dormant at zero. */
      basalBudRelease: number;
      /** Outward growth at emergence of the seedling and basal canes before gravitropic recovery. Dormant at zero. */
      basalDecumbency: number;
      /** Tendency for upper lateral buds and extending shoots to turn toward the sky. */
      shootOrthotropy: number;
      /** How little wood a hanging shoot lays down for its length: the length over the diameter of one that hangs with all its weight. A shoot that holds itself up keeps 36, and one between takes its share. None is under 2 mm thick at its base, the girth of a living tip. */
      twigSlenderness: number;
      /** How readily a young shoot's tip dies back into a thorn: its bud gives up, the shoot stops short, and its last `thornLength` turns to bare wood that ends in a point. A short shoot, which had little growth left, hardens first and a long one last; at 1 every shoot ends so, and a limb runs out in a thorn too until its bud grows on. A twig's thorn stays for as long as the twig does. Dormant at zero. */
      shootHardening: number;
      /** The length of a grown thorn, from its foot to its point. Read where `shootHardening` is above zero. */
      thornLength: number;
      /** How many prickles young bark bears, each a cone of cork that stands on the bark alone, as on a kapok's trunk. A trunk's bark widens as it thickens, and only the bark a year adds brings prickles of its own, so those that stand there move apart: a slow old trunk ends up nearly bare. Dormant at zero. */
      prickleDensity: number;
      /** How far a prickle that grows fast stands out of the bark at the age of `prickleLife`. Each adds cork every year at a pace of its own, so the young stand small among the old. On wood thinner than its foot it is as narrow as the wood; one more than three limb radii long stays shorter. Read where `prickleDensity` is above zero. */
      prickleLength: number;
      /** How far a prickle's point bends back toward the foot of its limb: at 0 it stands straight out, at 1 it is a rose's hook. Read where `prickleDensity` is above zero. */
      prickleHook: number;
      /** How long a prickle lasts in the mean before the bark sheds it, wearing down over its last years. Each has its own span, from half of this to one and a half times it. Read where `prickleDensity` is above zero. */
      prickleLife: number;
      /** How much of a prickle is a young shoot's own skin, which comes with the shoot and is full grown in its first season, as on a rose's cane; the rest is cork that each year adds, as on a kapok's trunk. At 1 the leafy shoots bear as many as `prickleDensity` says and later rings bring none, so those of a cane stay as they came; at 0 only limbs bear them. Read where `prickleDensity` is above zero. */
      prickleEarly: number;
      /** How long a dead limb stands before it falls, by its thickness: a piece 3 cm thick stands three times this many years, and falls with what bore it. A limb wears back from its thin ends, and a stub is the last to go. At zero a limb is gone the year it dies. That the time goes with the thickness is our reasoning and not taken from a source. */
      deadWoodYearsPerCm: number;
    };
    roots: {
      /** Share of stem bending capacity the species strives to carry on surface lateral roots; dormant at zero. A tree whose `coarseRootRatio` cannot pay for it gets the share its wood affords, and its measures say how much is missing. */
      plate: number;
      /** Real-valued count of major surface lateral roots leaving the collar. */
      count: number;
      /** Section height-over-width ratio at the trunk collar minus one (0 round, >0 fluted buttress). */
      buttress: number;
      /** Surface root exposure along the lateral outside the collar (0 buried past collar, 1 high riding); collar buttress stays anchored 0.6a below ground per the emitter rule. */
      exposure: number;
      /** Nominal lateral length from the collar in radii of the collar's structural wood, which is the whole collar where it holds no storage parenchyma. Each root enters the soil before its tip. */
      reach: number;
      /** Horizontal heading wander amplitude and gentle vertical undulation along surface roots. */
      sinuosity: number;
      /** Expected area-conserving fork sites per 1.2 metres of surface root run. */
      forking: number;
      /** Propensity of mature stem and limb tissue to initiate roots above ground, dormant at zero. */
      adventitiousRooting: number;
      /** Tolerance of drying that sustains root initiation farther from soil and on higher orders. */
      aerialPersistence: number;
      /** Strength of downward turning as an emerging root grows away from its bearer. */
      rootGravitropism: number;
    };
  };
}

/** What a control does to the tree; the panel's groups. */
export type Group = "size" | "form" | "branching" | "leaves" | "flowers" | "bark" | "supernatural" | "advanced";

export const GROUPS: readonly { id: Group; title: string }[] = [
  { id: "size", title: "size and age" },
  { id: "form", title: "trunk and form" },
  { id: "branching", title: "branching" },
  { id: "leaves", title: "leaves and fronds" },
  { id: "flowers", title: "flowers and fruit" },
  { id: "bark", title: "bark and colour" },
  { id: "supernatural", title: "supernatural" },
  { id: "advanced", title: "advanced" },
];

/** One catalogue row, as a control reads it. */
export interface Parameter {
  /** The row's JSON pointer on the wire. */
  path: string;
  /** Its label: the key, spaced, unless the catalogue words it. */
  label: string;
  kind: "real" | "count" | "switch";
  /** An unset value is admitted and means "none stated". */
  optional: boolean;
  meaning: string;
  unit: string;
  /** The admitted values: `lowOpen` refuses `low` itself, `zero` admits zero besides. */
  low: number;
  high: number;
  lowOpen: boolean;
  zero: boolean;
  /** Where the row lies dormant; empty where it always acts. */
  applies: string;
  /** Who reads it, from the stages the catalogue names: the direct build, only the removed growth path, or no production stage. */
  reach: "mature" | "growth" | "deprecated";
  group: Group;
  /** Whether the drawing reads it, so it may change the tree's looks and not its shape. */
  drawn?: true;
  /** Tuning window and small step for this parameter, where available. */
  dial?: { window: [number, number]; step: number };
}

export const PARAMETERS: readonly Parameter[] = [
  { path: "/age", label: "age", kind: "real", optional: false, meaning: "The specimen's age in years: the engine grows the family's species for this many years, so the tree is the one it is at that age (fn-198). A whole number of years.", unit: "years", low: 0, high: 1000000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "size" },
  { path: "/skeleton/seed", label: "seed", kind: "count", optional: false, meaning: "The specimen: every stage keys its random stream by it, so another seed draws another tree of the same family.", unit: "-", low: 0, high: 4294967295, lowOpen: false, zero: false, applies: "", reach: "mature", group: "advanced" },
  { path: "/skeleton/bias/supernatural/enabled", label: "enabled", kind: "switch", optional: false, meaning: "Whether the supernatural field bends the wood. Off, the bias reads the amplitude, wavelength and spiral as zero.", unit: "switch", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "supernatural" },
  { path: "/skeleton/bias/supernatural/writheAmplitude", label: "writhe amplitude", kind: "real", optional: false, meaning: "How far a branch may wander from a straight course, as a share of the tree's height. Raising it makes the wood wind and stray more. At zero the wood holds a straight course and the spiral rate does nothing, and any rise starts the wander.", unit: "share of height", low: 0, high: Infinity, lowOpen: false, zero: false, applies: "`enabled` off", reach: "mature", group: "supernatural", dial: { window: [0, 0.165], step: 0.025 } },
  { path: "/skeleton/bias/supernatural/writheWavelength", label: "writhe wavelength", kind: "real", optional: false, meaning: "How long each of those wanders runs, as a share of the height. Raising it gives fewer, lazier bends; lowering it gives tighter kinks.", unit: "share of height", low: 0, high: Infinity, lowOpen: true, zero: false, applies: "`enabled` off, or `writheAmplitude` zero", reach: "mature", group: "supernatural", dial: { window: [0.225, 0.675], step: 0.05 } },
  { path: "/skeleton/bias/supernatural/spiralRate", label: "spiral rate", kind: "real", optional: false, meaning: "How many full turns the wander winds around the trunk over the tree's height. Raising it tightens the spiral. At zero the wander winds around nothing, and any rise starts the spiral.", unit: "turns over the height", low: 0, high: Infinity, lowOpen: false, zero: false, applies: "`enabled` off, or `writheAmplitude` zero", reach: "mature", group: "supernatural", dial: { window: [0, 3.9], step: 0.5 } },
  { path: "/skeleton/bias/supernatural/maxWritheMagnitude", label: "max writhe magnitude", kind: "real", optional: false, meaning: "The ceiling on how hard the wander may pull in any one step, so the other writhe rows cannot bend the wood arbitrarily.", unit: "-", low: 0, high: 8, lowOpen: false, zero: false, applies: "", reach: "mature", group: "supernatural", dial: { window: [0, 8], step: 1 } },
  { path: "/skeleton/twigs/twig/diameter", label: "leaf box: twig thickness", kind: "real", optional: false, meaning: "The leaf box's reach where foliage sits on twigs, as the thickness of the wood a leaf station is seated on, in metres; the engine sizes the grown wood itself (fn-198).", unit: "m", low: 0.000001, high: 1000000, lowOpen: false, zero: false, applies: "`canopy.shootRadius` above zero", reach: "mature", group: "advanced", dial: { window: [0.000001, 1000000], step: 0.001 } },
  { path: "/skeleton/twigs/twig/internodeLength", label: "internode length", kind: "real", optional: false, meaning: "Metres between the joints of a shoot in the middle of a year's growth, where its leaves stand and leave their scars. Raising it spaces them further apart; short of 3 mm a shoot shows none.", unit: "m", low: 0.000001, high: 1000000, lowOpen: false, zero: false, applies: "a crown of fronds (`rosetteFronds` above zero)", reach: "mature", group: "leaves", dial: { window: [0.000001, 1000000], step: 0.015 } },
  { path: "/skeleton/twigs/twig/stationsPerInternode", label: "stations per internode", kind: "count", optional: false, meaning: "How many leaf stations sit at each joint, each turned its own share of a full turn around the shoot. Raising it crowds more leaves onto the same joints.", unit: "stations", low: 1, high: 32, lowOpen: false, zero: false, applies: "a crown of fronds (`rosetteFronds` above zero)", reach: "mature", group: "leaves", dial: { window: [1, 32], step: 1 } },
  { path: "/radii/trunkRadius", label: "leaf box: wood radius", kind: "real", optional: false, meaning: "The leaf box's reach where foliage sits on slender wood, as a trunk radius at the ground that is a share of the tree's height; the engine sizes the grown wood itself (fn-198).", unit: "share of height", low: 0.000004, high: 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, lowOpen: false, zero: false, applies: "`canopy.shootRadius` zero", reach: "mature", group: "advanced", dial: { window: [0.000004, 0.023], step: 0.002 } },
  { path: "/surface/radialSegments", label: "radial segments", kind: "count", optional: false, meaning: "How many sides each piece of wood is drawn with. Raising it makes the wood rounder and smoother, and costs triangles.", unit: "sides", low: 3, high: 64, lowOpen: false, zero: false, applies: "", reach: "mature", group: "advanced", dial: { window: [3, 64], step: 2 } },
  { path: "/surface/cambialFluting", label: "cambial fluting", kind: "real", optional: false, meaning: "Organic cambial fluting forms musclewood ridges like sinew along mature trunks and major boughs. Thickened ridges follow vascular strands from root sectors toward the scaffold branches they feed and fade above each fork. Zero leaves stems unfluted. Slender wood and surface roots stay smooth.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", dial: { window: [0, 1], step: 0.1 } },
  { path: "/surface/spiralGrain", label: "spiral grain", kind: "real", optional: false, meaning: "Natural helical spiral grain and twisted trunk vascular flow along the wood, in normalized turns over the tree's height (negative left-handed, positive right-handed; ±1 reaches ±2 full turns). Zero leaves grain straight. Grain twists the bark and bends vascular strands between their anchors.", unit: "turns / 2", low: -1, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", dial: { window: [-1, 1], step: 0.15 } },
  { path: "/surface/flareRadius", label: "flare radius", kind: "real", optional: false, meaning: "How much wider the trunk is where it meets the ground, as a multiple of its own radius. Raising it gives a broader buttress.", unit: "multiple of radius", low: 1, high: 8, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form", dial: { window: [1, 8], step: 0.2 } },
  { path: "/surface/flareFalloff", label: "flare falloff", kind: "real", optional: false, meaning: "How far up the trunk that flare reaches, as a share of the height. Raising it carries the swelling further up the bole.", unit: "share of height", low: 0.0001, high: 1, lowOpen: false, zero: false, applies: "`flareRadius` one", reach: "mature", group: "form", dial: { window: [0.0001, 1], step: 0.15 } },
  { path: "/surface/flareDepth", label: "flare depth", kind: "real", optional: false, meaning: "How deep the trunk's base is sunk below the ground, as a share of the height. Raising it buries more of the flare.", unit: "share of height", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form", dial: { window: [0, 1], step: 0.15 } },
  { path: "/surface/forkSocket", label: "fork socket", kind: "real", optional: false, meaning: "How deeply a child branch is set into its parent at a fork. Raising it sinks the junction further in, so the two read as one piece of wood rather than two tubes meeting.", unit: "share", low: 0, high: 0.9, lowOpen: false, zero: false, applies: "a stem that never forks", reach: "mature", group: "form", dial: { window: [0, 0.9], step: 0.15 } },
  { path: "/surface/socketContainment", label: "socket containment", kind: "real", optional: false, meaning: "Fraction of the parent's inscribed radius available for a socket.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`forkSocket` zero", reach: "mature", group: "form", dial: { window: [0, 1], step: 0.15 } },
  { path: "/surface/forkSwell", label: "fork swell", kind: "real", optional: false, meaning: "How much wood thickens at a fork. Raising it leaves a more pronounced collar where a branch leaves its parent.", unit: "multiple of radius", low: 1, high: 4, lowOpen: false, zero: false, applies: "a stem that never forks", reach: "mature", group: "form", dial: { window: [1, 4], step: 0.5 } },
  { path: "/canopy/shootRadius", label: "shoot radius", kind: "real", optional: false, meaning: "Wood at or below this fraction of the root radius bears foliage of its own, beside whatever the twig layer marks. Zero leaves the twigs alone with it; without a twig layer it is what selects the terminal shoots.", unit: "share of root radius", low: 0, high: 1, lowOpen: false, zero: false, applies: "every grown tree: only leaves set along bare wood read it", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.005 } },
  { path: "/canopy/spacing", label: "spacing", kind: "real", optional: false, meaning: "Metres between leaves along a shoot, as a share of the tree's height. Raising it spreads the leaves further apart, so the crown carries fewer of them.", unit: "share of height", low: 0.001, high: 1000000, lowOpen: false, zero: false, applies: "only a placement with no twig table reads it, which no production caller passes", reach: "deprecated", group: "leaves" },
  { path: "/canopy/clump", label: "clump", kind: "count", optional: false, meaning: "How many extra leaves are gathered at the end of a shoot that has no twig layer. Raising it packs a denser tuft at the tip.", unit: "leaves", low: 0, high: 64, lowOpen: false, zero: false, applies: "only a placement with no twig table reads it, which no production caller passes", reach: "deprecated", group: "leaves" },
  { path: "/canopy/clumpSpan", label: "clump span", kind: "real", optional: false, meaning: "How far back from the tip that tuft is scattered, as a share of the shoot's length. Raising it spreads the tuft further down the shoot.", unit: "share of the shoot", low: 0, high: 1, lowOpen: false, zero: false, applies: "only a placement with no twig table reads it, which no production caller passes", reach: "deprecated", group: "leaves" },
  { path: "/canopy/outward", label: "outward", kind: "real", optional: false, meaning: "How far a leaf turns away from the trunk. Raising it points the leaves outward, away from the tree's axis.", unit: "-", low: -1, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)", reach: "mature", group: "leaves", dial: { window: [-1, 1], step: 0.25 } },
  { path: "/canopy/upward", label: "upward", kind: "real", optional: false, meaning: "How far a leaf turns toward the sky, against a radial of length 1. Raising it tips the leaves up; at -1 a level leaf points half down, at -4 it hangs.", unit: "-", low: -4, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)", reach: "mature", group: "leaves", dial: { window: [-4, 1], step: 0.25 } },
  { path: "/canopy/forwardLean", label: "forward lean", kind: "real", optional: false, meaning: "Lean along the shoot, as a fraction of the radial off the wood.", unit: "share of the radial", low: -1, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)", reach: "mature", group: "leaves", dial: { window: [-1, 1], step: 0.25 } },
  { path: "/canopy/leanRise", label: "lean rise", kind: "real", optional: false, meaning: "Further lean along the shoot on radials that face upward.", unit: "share of the radial", low: -2, high: 2, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or free needles combed flat (`sprayFlatten` one, `oppositeLeaves` and `scaleAppress` zero), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)", reach: "mature", group: "leaves", dial: { window: [-2, 2], step: 0.5 } },
  { path: "/canopy/surfaceContact", label: "surface contact", kind: "real", optional: false, meaning: "The station sits on the shoot axis at 0 and on the wood's own contact surface at 1; the surface is built whenever it is positive.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/scatter", label: "scatter", kind: "real", optional: false, meaning: "The degrees a leaf may be turned at random from where it was placed. Raising it leaves the crown less combed.", unit: "degrees", low: 0, high: 90, lowOpen: false, zero: false, applies: "round needles (`sectionRoundness` one) and no fronds", reach: "mature", group: "leaves", dial: { window: [0, 90], step: 15 } },
  { path: "/canopy/size", label: "size", kind: "real", optional: false, meaning: "The size every leaf is drawn at, as a multiple of the element's own dimensions. Raising it enlarges every leaf.", unit: "multiple of the element", low: 0, high: 1000, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 1000], step: 0.15 } },
  { path: "/canopy/sizeVariation", label: "size variation", kind: "real", optional: false, meaning: "How far leaf size varies leaf to leaf, as a share of that size. Raising it mixes larger and smaller leaves more widely.", unit: "share", low: 0, high: 0.9, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves", dial: { window: [0, 0.9], step: 0.15 } },
  { path: "/canopy/limbClumping", label: "limb clumping", kind: "real", optional: false, meaning: "How far into each limb system the gap between it and its neighbours reaches, as a share of the way from their shared boundary to the system's centre: each limb system then keeps a rounded leaf mass of its own. Zero, the neutral, thins nothing.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "every tree as drawn: read by a field and by leaves set along bare wood", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/clumpSystemOrder", label: "clump system order", kind: "count", optional: false, meaning: "How deep a lateral may be and still start a limb system of its own. Raising it parts the crown into more and smaller leaf masses; it does nothing until `limb_clumping` is above zero.", unit: "order", low: 0, high: Infinity, lowOpen: false, zero: false, applies: "every tree as drawn: read by a field and by leaves set along bare wood", reach: "mature", group: "advanced", dial: { window: [1, 5], step: 1 } },
  { path: "/canopy/clumpNeighbours", label: "clump neighbours", kind: "count", optional: false, meaning: "Nearest neighbours and cell crossings in the clumping approximation.", unit: "neighbours", low: 1, high: 4294967295, lowOpen: false, zero: false, applies: "every grown tree: only leaves set along bare wood read it", reach: "mature", group: "advanced" },
  { path: "/canopy/branchRosette", label: "branch rosette", kind: "real", optional: false, meaning: "Propensity for vigorous living branch tips to retain a rosette, its dead fronds and leaf bases. At zero only stem apices qualify.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`rosetteFronds` and `leafBases` both zero, or every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/rosetteFronds", label: "rosette fronds", kind: "real", optional: false, meaning: "Fronds the rosette bears at each eligible apex. At zero no rosette stands. A fraction is split by a keyed draw at each apex, which bears the whole count either side of it (fn-277).", unit: "fronds", low: 0, high: 128, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves", dial: { window: [0, 128], step: 1 } },
  { path: "/canopy/cauline", label: "cauline", kind: "real", optional: false, meaning: "The share of leaf-bearing wood that bears its leaves along it, cauline foliage as against a crown's alone: each run of leaf-bearing wood and each short shoot keeps its leaves by a keyed draw at this share. One, every one bears; at zero none does, as a palm bears its leaves only in its crown (fn-277).", unit: "share of leaf-bearing wood", low: 0, high: 1, lowOpen: false, zero: false, applies: "every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/rosetteDivergence", label: "rosette divergence", kind: "real", optional: false, meaning: "The degrees each successive frond is turned about the apex.", unit: "degrees", low: -360, high: 360, lowOpen: false, zero: false, applies: "no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)", reach: "mature", group: "leaves", dial: { window: [90, 180], step: 2 } },
  { path: "/canopy/rosettePitch", label: "rosette pitch", kind: "real", optional: false, meaning: "Degrees from the axis the youngest frond stands: 0 upright, 90 level, 180 hanging.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 180], step: 5 } },
  { path: "/canopy/rosettePitchSpread", label: "rosette pitch spread", kind: "real", optional: false, meaning: "How many degrees further than the youngest the oldest frond leans, so the crown opens from a spike to a skirt.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 180], step: 5 } },
  { path: "/canopy/rosetteDepth", label: "rosette depth", kind: "real", optional: false, meaning: "Metres below the apex the frond insertions are spread down the axis. At zero every frond leaves one point.", unit: "m", low: 0, high: 100, lowOpen: false, zero: false, applies: "no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)", reach: "mature", group: "leaves", dial: { window: [0, 4], step: 0.05 } },
  { path: "/canopy/leafletCount", label: "leaflet count", kind: "real", optional: false, meaning: "Leaflets one placement carries along its rachis. One is the single blade every family drew. A fraction is split by a keyed draw at each placement (fn-277). A grown shoot's leaf, one element shared by every spray, takes one of the two whole numbers at the fraction's own area, and so does a frond whose leaflets stay joined (`leaflet_join`), one element too.", unit: "leaflets", low: 1, high: 256, lowOpen: false, zero: false, applies: "`rachisLength` zero", reach: "mature", group: "leaves", dial: { window: [1, 256], step: 2 } },
  { path: "/canopy/rachisLength", label: "rachis length", kind: "real", optional: false, meaning: "Metres of rachis the leaflets are strung along. At zero the placement is one blade whatever the count says. A placement on wood draws no rachis, so there its leaflets stand at its point as one tuft (fn-309). A grown shoot's own compound leaf draws it, straight on from its petiole's end (palmate-compound-and-fan-fronds R13).", unit: "m", low: 0, high: 1000, lowOpen: false, zero: false, applies: "`leafletCount` one", reach: "mature", group: "leaves", dial: { window: [0, 8], step: 0.1 } },
  { path: "/canopy/leafletPitch", label: "leaflet pitch", kind: "real", optional: false, meaning: "The degrees a leaflet leaves its rachis.", unit: "degrees", low: 0, high: 90, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 90], step: 3 } },
  { path: "/canopy/rachisArch", label: "rachis arch", kind: "real", optional: false, meaning: "How far the rachis bends out of the straight line from its station, as a share of its length. Positive arches up, negative droops.", unit: "share of the rachis", low: -1, high: 1, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [-1, 1], step: 0.05 } },
  { path: "/canopy/terminalLeaflet", label: "terminal leaflet", kind: "real", optional: false, meaning: "Whether a single leaflet closes the rachis's end, blended 0 to 1: the last leaflet turns from standing off the rachis to lying along it.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/petioleShare", label: "petiole share", kind: "real", optional: false, meaning: "The share of a frond's stalk below its first leaflet. The stalk grows this stretch before it lays a leaflet, and the leaflets share what is left, each at its own angle: where a fan gathers them (`leafletFanSpread`) it turns them too. At zero they begin at the stalk's foot.", unit: "share", low: 0, high: 0.9, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 0.9], step: 0.05 } },
  { path: "/canopy/leafletFanSpread", label: "leaflet fan spread", kind: "real", optional: false, meaning: "How far a placement's leaflets are gathered from along its rachis to its end, the hastula: at zero the pinnate leaf, each leaflet at its own station; rising, the leaflet-bearing span shortens toward the rachis's end and each leaflet turns toward its place in the fan (`leafletFanArc`), through the costapalmate leaf; at one every leaflet leaves the one point, the palmate leaf, and what was rachis is all petiole.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/leafletFanArc", label: "leaflet fan arc", kind: "real", optional: false, meaning: "The degrees the gathered leaflets fan across about the rachis's end, evenly and centred on the rachis's own direction there: half a turn is a palmate hand, most of a turn a fan palm's blade.", unit: "degrees", low: 0, high: 360, lowOpen: false, zero: false, applies: "`leafletFanSpread` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 360], step: 5 } },
  { path: "/canopy/leafletTaper", label: "leaflet taper", kind: "real", optional: false, meaning: "The share of its size a compound leaf's basal pair of leaflets gives up: each pair toward the tip gives up evenly less and the last leaflet of an odd count none, so the leaf's outline narrows to its base as a horse chestnut's hand and a fan palm's outer segments do. The basal pair keeps at least a tenth of its size, so every leaflet stays a drawn blade.", unit: "share", low: 0, high: 0.9, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 0.9], step: 0.05 } },
  { path: "/canopy/leafletEstablishment", label: "leaflet establishment", kind: "real", optional: false, meaning: "How much of its blades an axis's young tip needs to reach full strength, from the first on. `leaflet_taper` acts over that span only: at one the leaflets lengthen all the way to the leaf's tip, at a sixth over the lowest few pairs. The longest pair follows from this rise and `leaflet_decline`'s loss. Leaflets divided again (`pinna_continuation`) bear their own small blades by both.", unit: "share", low: 0.01, high: 1, lowOpen: false, zero: false, applies: "`leafletTaper` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0.01, 1], step: 0.05 } },
  { path: "/canopy/leafletDecline", label: "leaflet decline", kind: "real", optional: false, meaning: "How much of its strength an axis's tip has lost by its end, by the square of the way there, so the last leaflets are the smallest. A fern's frond runs to nearly nothing (0.95); a date palm's top leaflets keep about half the middle ones' length (0.54 to 0.68 over three cultivars). At zero the tip never tires.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/rachisDecline", label: "rachis decline", kind: "real", optional: false, meaning: "How far an axis's own growth weakens with the blades it lays (`leafletDecline`), so that the stalk between two leaflets shortens toward the tip as the leaflets do and they stand as close there as below. A leaflet that divides again lays its small blades so too. At zero they stand evenly, however small they grow.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`leafletDecline` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.2 } },
  { path: "/canopy/pinnaContinuation", label: "pinna continuation", kind: "real", optional: false, meaning: "How strongly a compound leaflet continues to bear smaller blades along its midrib. At zero the leaflet remains undivided. The small blades are the element's own outline, blunt or pointed, with its teeth, and their number follows from its length over its width. A frond divides by one law again and again: past one the small blades are cut into lobes in their turn, and at two these all but reach the blade's own midrib.", unit: "ratio", low: 0, high: 2, lowOpen: false, zero: false, applies: "a card, or `leafletCount` one, or `rachisLength` zero, or spines (`acanthophylls` above zero), or a whole frond beside `cauline` leaves, or a frond still establishing", reach: "mature", group: "leaves", dial: { window: [0, 2], step: 0.05 } },
  { path: "/canopy/leafletJoin", label: "leaflet join", kind: "real", optional: false, meaning: "How far neighbouring segments of a divided leaf stay joined, as a share of their length from the base. A palm's blade grows as one folded sheet and comes apart along its folds from the margin inward; this is the share that never does, so the published depth of the split is one less it: a blade \"split about half its length\" is 0.5, one divided three quarters of the way 0.25. Fan palms run from nearly free segments (Trachycarpus fortunei, 0.25) through 0.5 (Washingtonia) to about 0.67 (the centre of an adult W. robusta blade; Prigge and Gibson, UCLA). At zero every segment is its own blade. Above it a rosette's leaf is one placement of one closed surface, folded at every rib and seam as deep as the segment's own section; its light is still read segment by segment, and its whole blade keeps its shape in every view. Between 0 and 0.1 the margin's teeth and lobes fade out, and a frond made while the crown establishes is the mature blade drawn smaller, a simplification. Where the leaflets divide again (`pinna_continuation`) it joins their small blades instead, one order down, and the leaflets stay free. Its web closes however short it is, and at full division a leaflet is one sheet that keeps its shape.", unit: "share", low: 0, high: 0.95, lowOpen: false, zero: false, applies: "a card, or `leafletCount` below two, or `rachisLength` zero, or a rosette beside `cauline` leaves", reach: "mature", group: "leaves", dial: { window: [0, 0.95], step: 0.05 } },
  { path: "/canopy/rachisWidth", label: "rachis width", kind: "real", optional: false, meaning: "Metres across a frond's rachis where it leaves the stem (fn-283): each frond whose leaflets string along a rachis hangs it as wood through its leaflet stations, at this width scaled by the frond's size and tapering to its tip. At zero no rachis is drawn.", unit: "m", low: 0, high: 10, lowOpen: false, zero: false, applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 10], step: 0.05 } },
  { path: "/canopy/leafBases", label: "leaf bases", kind: "real", optional: false, meaning: "Bases of shed fronds the stem keeps below its crown, clothing the trunk. At zero the trunk is bare and the bark is what it always was; any rise carries the crown's own spiral down it.", unit: "bases", low: 0, high: 256, lowOpen: false, zero: false, applies: "`leafBaseLength` zero", reach: "mature", group: "form", dial: { window: [0, 256], step: 4 } },
  { path: "/canopy/leafBaseLength", label: "leaf base length", kind: "real", optional: false, meaning: "Metres a retained base stands out from the bark. At zero no base is drawn whatever the count says.", unit: "m", low: 0, high: 10, lowOpen: false, zero: false, applies: "`leafBases` zero", reach: "mature", group: "form", dial: { window: [0, 10], step: 0.05 } },
  { path: "/canopy/leafBaseRadius", label: "leaf base radius", kind: "real", optional: false, meaning: "How thick a base is where it leaves the bark, as a share of the stem's own radius there. Raising it leaves a broader boot.", unit: "share of stem radius", low: 0, high: 1, lowOpen: false, zero: false, applies: "no leaf base", reach: "mature", group: "form", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/leafBasePitch", label: "leaf base pitch", kind: "real", optional: false, meaning: "Degrees from the stem's axis a base points: 0 flat against the trunk, 90 square out of it, 180 turned back down.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "no leaf base", reach: "mature", group: "form", dial: { window: [0, 180], step: 5 } },
  { path: "/canopy/leafBaseWeathering", label: "leaf base weathering", kind: "real", optional: false, meaning: "How far the lowest and oldest base is worn back against the newest, in both its length and its girth. At zero every base stands full down the whole trunk, and any rise wears the foot away.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no leaf base", reach: "mature", group: "form", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/stemFibre", label: "stem fibre", kind: "real", optional: false, meaning: "The share of a stem below its crown that is under loose fibre. A tree fern's stem sends roots down its own outside, and a palm's dead leaf leaves the woven fibre of its sheath; either stands loose of the bark and breaks the trunk's outline. At zero the stem sheds all it makes, as a coconut palm does.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`stemFibreLength` zero, or `rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.1 } },
  { path: "/canopy/stemFibreLength", label: "stem fibre length", kind: "real", optional: false, meaning: "Metres one fibre grows to. A long one hangs straight down by its own weight, a short one lies at the angle it was woven or grew at.", unit: "m", low: 0, high: 3, lowOpen: false, zero: false, applies: "`stemFibre` zero, or `rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 3], step: 0.05 } },
  { path: "/canopy/stemFibreWear", label: "stem fibre wear", kind: "real", optional: false, meaning: "The share of its fibre a stem has lost by its foot, where it has stood longest. Roots live on and none is lost; a dead leaf's sheath rots and falls.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`stemFibre` zero, or `stemFibreLength` zero, or `rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.1 } },
  { path: "/canopy/leafBaseWidth", label: "leaf base width", kind: "real", optional: false, meaning: "How broad a retained base is across the trunk, as a share of the cell the crown's spiral gives it on the bark: at 1 every base meets its neighbours edge to edge whatever the count and the trunk's girth, below it the bark shows between them and above it they crowd into each other. At zero the base is the round peg the radius row sizes; as the width rises it turns into its cell by degree, and is all cell once that is half as broad as the peg, at 1 at the latest.", unit: "share of the lattice cell", low: 0, high: 2, lowOpen: false, zero: false, applies: "no leaf base", reach: "mature", group: "form", dial: { window: [0, 2], step: 0.05 } },
  { path: "/canopy/leafBaseFlatness", label: "leaf base flatness", kind: "real", optional: false, meaning: "How flat-sided a lattice base is drawn: 0 the ellipse through its cell's corners, 1 the cell itself, a diamond with flat faces that meets each neighbour along a straight edge and is cut square at its outer end. At zero the section stays round, and at no width it reads nothing.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no leaf base, or `leafBaseWidth` zero", reach: "mature", group: "form", dial: { window: [0, 1], step: 0.1 } },
  { path: "/canopy/acanthophylls", label: "acanthophylls", kind: "real", optional: false, meaning: "Leaflets at a frond's base borne as spines rather than blades. At zero the frond carries blades all the way down; any rise hardens that many of them.", unit: "leaflets", low: 0, high: 256, lowOpen: false, zero: false, applies: "`acanthophyllLength` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 256], step: 1 } },
  { path: "/canopy/acanthophyllLength", label: "acanthophyll length", kind: "real", optional: false, meaning: "The share of a leaflet's own size a spine is drawn at. At zero no spine is drawn whatever the count says.", unit: "share of a leaflet", low: 0, high: 1, lowOpen: false, zero: false, applies: "`acanthophylls` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/acanthophyllPitch", label: "acanthophyll pitch", kind: "real", optional: false, meaning: "The degrees a spine leaves the rachis, in place of the leaflet's own pitch.", unit: "degrees", low: 0, high: 90, lowOpen: false, zero: false, applies: "no spine", reach: "mature", group: "leaves", dial: { window: [0, 90], step: 3 } },
  { path: "/canopy/skirtFronds", label: "skirt fronds", kind: "real", optional: false, meaning: "Dead fronds a rosette keeps below its living crown, continuing the crown's own spiral down the stem. At zero no frond is kept and the crown ends at its oldest living frond; any rise hangs that many.", unit: "fronds", low: 0, high: 128, lowOpen: false, zero: false, applies: "`skirtLength` zero, or `rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 128], step: 2 } },
  { path: "/canopy/skirtPitch", label: "skirt pitch", kind: "real", optional: false, meaning: "Degrees from the axis a dead frond hangs: 0 upright, 90 level, 180 collapsed straight down against the stem. Where its stalk gives way (`skirtWilt`) it leaves the stem at this angle and hangs lower.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "no dead frond", reach: "mature", group: "leaves", dial: { window: [0, 180], step: 5 } },
  { path: "/canopy/skirtLength", label: "skirt length", kind: "real", optional: false, meaning: "A dead frond's length as a share of a living one's, rachis and leaflets alike. At zero no dead frond is drawn whatever the count says.", unit: "share of a living frond", low: 0, high: 1, lowOpen: false, zero: false, applies: "`skirtFronds` zero, or `rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/skirtWilt", label: "skirt wilt", kind: "real", optional: false, meaning: "How fast a dead frond's stalk loses its stiffness: the times it falls to a third or so (1/e) in one life of a living frond. The stalk then bends under what it carries (`frondSag`) more and more, from its tip down to its foot, until it hangs beside the stem. So each dead frond hangs as low as the time since it died has let it. At zero a dead stalk stays as stiff as it was.", unit: "per life", low: 0, high: 100, lowOpen: false, zero: false, applies: "no dead frond, or `frondSag` zero, or a stalk without a course: no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)", reach: "mature", group: "leaves", dial: { window: [0, 100], step: 3 } },
  { path: "/canopy/frondLife", label: "frond life", kind: "real", optional: false, meaning: "The years a living frond lives (fn-270 R5b): a rosette makes its living crown's count over that many years, its fronds aged by their place on the spiral, this year's emerging over its stem's elongation and unfolding by its expansion, the oldest passing into the skirt and out of it as new ones emerge above. At zero the crown makes none and stands as it is all year.", unit: "years", low: 0, high: 100, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 100], step: 3 } },
  { path: "/canopy/frondEstablishment", label: "frond establishment", kind: "real", optional: false, meaning: "The years a rosette's crown takes to make a mature frond (fn-275 R2, R2a): a frond is made at a share of its size set by the crown's age when it was made, along the logistic course from `frondEarlyShare` to whole over these years, and keeps it for its life; the stem the rosette crowns widens by the same course and waits at the ground until the crown is established. At zero every frond is made whole and the stem rises from its first year.", unit: "years", low: 0, high: 100, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 100], step: 1 } },
  { path: "/canopy/frondEarlyShare", label: "frond early share", kind: "real", optional: false, meaning: "The share of a mature frond's size a crown's first frond is made at while it establishes, and of its stem's girth where the stem was first laid (fn-275 R2, R2a).", unit: "share of a mature frond", low: 0, high: 1, lowOpen: false, zero: false, applies: "`frondEstablishment` zero", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/frondVariation", label: "frond variation", kind: "real", optional: false, meaning: "How far the fronds of a crown differ in vigour, each by one draw from its own key: a strong one is that share longer in all its parts and stands that share steeper, a weak one is shorter and leans further out. At zero every frond is the crown's mean.", unit: "share", low: 0, high: 0.9, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 0.9], step: 0.05 } },
  { path: "/canopy/stemBurial", label: "stem burial", kind: "real", optional: false, meaning: "How far into the soil a rosette's stem has been drawn, as the roots of a ground fern draw its rhizome: the stem stands that much lower than it grew. A frond of a crown below the soil starts upright and has turned to its lean by the time it is out, so each leaves the ground a little apart from the rest. At zero the stem stands where it grew.", unit: "m", low: 0, high: 2, lowOpen: false, zero: false, applies: "`rosetteFronds` zero", reach: "mature", group: "leaves", dial: { window: [0, 2], step: 0.01 } },
  { path: "/canopy/frondSag", label: "frond sag", kind: "real", optional: false, meaning: "How far the weight of a frond's blade bends its stalk: the weight times the length squared, over the stalk's stiffness at its foot. The stalk is stiffest there and thins to its tip, so it rises, arches over and hangs at the end, and a frond that leans far bends more than one that stands. It is the same for a large and a small frond of one build. A frond joined into one blade (`leafletJoin`) stays stiff. At zero the stalk holds its arch.", unit: "ratio", low: 0, high: 50, lowOpen: false, zero: false, applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)", reach: "mature", group: "leaves", dial: { window: [0, 50], step: 0.5 } },
  { path: "/canopy/frondWander", label: "frond wander", kind: "real", optional: false, meaning: "How unevenly a frond's stalk grows: the most any stretch of it turns to one side, up or down and about itself, in radians over a whole length. Each frond draws its own from its own key, so its stalk winds and its blade shows its top, its edge and its underside. A frond joined into one blade (`leafletJoin`) grows straight. At zero every stalk does.", unit: "rad", low: 0, high: 10, lowOpen: false, zero: false, applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)", reach: "mature", group: "leaves", dial: { window: [0, 10], step: 0.3 } },
  { path: "/canopy/frondTwist", label: "frond twist", kind: "real", optional: false, meaning: "How far askew the cells of a frond's stalk grow: the most any stretch of it twists about its own length, in radians over a whole length. Cells that run aslant round the stalk twist it as they lengthen. Each frond draws from its own key which way and how far, a stretch at a time, so few twist by the whole of it. The twist bends no stalk by itself; it turns the blade, and with it the side an arch or uneven growth (`frondWander`) bends toward. A frond joined into one blade (`leafletJoin`) grows untwisted. At zero the row adds no twist of its own; uneven growth still turns a stalk.", unit: "rad", low: 0, high: 10, lowOpen: false, zero: false, applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)", reach: "mature", group: "leaves", dial: { window: [0, 10], step: 0.3 } },
  { path: "/canopy/frondUnrolling", label: "frond unrolling", kind: "real", optional: false, meaning: "The share of its life a frond spends unrolling. A fern makes its frond rolled up, the tip inmost, and opens it from the foot: what is still rolled is short and its leaflets small, and both grow to their size as they open. So a crown has as many curled young fronds in its middle as it makes in that time. A frond joined into one blade (`leafletJoin`) is made open, and at zero every frond is.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/leafletLoss", label: "leaflet loss", kind: "real", optional: false, meaning: "The share of its lowest leaflets a frond has lost by the end of its life. They die singly, the first grown first: a young frond has them all, an old one is brown and gapped toward its foot. Of those that died half still hang withered and half have fallen. A frond joined into one blade (`leafletJoin`) loses none. A dead frond goes on losing them, all alike and faster, until a bare stalk hangs (`skirtFronds`). At zero every leaflet lives as long as its frond and stays on it.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/sprayFlatten", label: "spray flatten", kind: "real", optional: false, meaning: "Flattens shoot foliage orientation and placement from 3D radial scatter (0, dormant) into planar, overlapping, forward-imbricated conifer branchlet sprays hugging the lateral shoot plane (1). A shoot of scales or awls forks all round at 0 and flat at 1.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/sideBudBreak", label: "side bud break", kind: "real", optional: false, meaning: "How readily the side buds of a forked shoot open, as the share of them that do. Those near the tip open first, and those on the shoot itself before those on its branches, so with fewer open a shoot is a few long cords with air between them. A bud that opens grows its branch out by degree. Every bud opens at one, and at zero the shoot is a single cord.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds, or broad leaves, or no leaf pressed to its shoot (`scaleAppress` zero), or a card", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/oppositeLeaves", label: "opposite leaves", kind: "real", optional: false, meaning: "Opposite-decussate leaf pairing share along leaf-bearing shoots (0 alternate/spiral, 1 opposite 180-degree pairs rotating 90 degrees at each successive station while conserving modeled optical leaf area); dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/axillaryFlush", label: "axillary flush", kind: "real", optional: false, meaning: "Expansion of short leafy shoots in the axils of primary leaves.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or a crown of fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/apicalTuft", label: "apical tuft", kind: "real", optional: false, meaning: "Share of active shoot growth at free leafy tips. Rising values taper fine terminal wood and tuck smaller emerging leaves along the axis.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.15 } },
  { path: "/canopy/basalShedding", label: "basal shedding", kind: "real", optional: false, meaning: "Fraction of grown height over which shoots shed basal foliage. The lowest fifth is bare. Retention and leaf size rise toward the top of the zone. Zero preserves every station.", unit: "share of height", low: 0, high: 1, lowOpen: false, zero: false, applies: "`cauline` zero, or every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.05 } },
  { path: "/canopy/caulineStemShare", label: "cauline stem share", kind: "real", optional: false, meaning: "Share of foliage retained directly on young stems as lateral twigs recede.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.3 } },
  { path: "/canopy/leafSplay", label: "leaf splay", kind: "real", optional: false, meaning: "Outward opening of mature needles while new needles cup the shoot tip.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "broad leaves, or `cauline` zero, or every shoot ends in fronds", reach: "mature", group: "leaves", dial: { window: [0, 1], step: 0.3 } },
  { path: "/canopy/maxInstances", label: "max instances", kind: "count", optional: false, meaning: "Hard total budget. Exceeding it returns an error, never partial foliage.", unit: "leaves", low: 1, high: 18446744073709552000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "advanced" },
  { path: "/element/connectorLength", label: "connector length", kind: "real", optional: false, meaning: "Metres of petiole or woody peg below the blade, excluded from unit dimensions. Every element carries one.", unit: "m", low: 0.000001, high: 1000, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", dial: { window: [0.000001, 0.0325], step: 0.005 } },
  { path: "/element/length", label: "length", kind: "real", optional: false, meaning: "Blade/needle longitudinal extent, excluding connector, in metres.", unit: "m", low: 0.0001, high: 1000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves", dial: { window: [0.0001, 1000], step: 0.025 } },
  { path: "/element/width", label: "width", kind: "real", optional: false, meaning: "The greatest width of the blade's outline in metres, across the midrib. A coarse mesh is drawn a little wider, so that it covers what the outline does. Raising it makes every leaf broader.", unit: "m", low: 0.0001, high: 1000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves", dial: { window: [0.0001, 1000], step: 0.015 } },
  { path: "/element/widestAt", label: "widest at", kind: "real", optional: false, meaning: "Where the blade is widest, as a share of the way from its base to its tip. Raising it carries the widest point toward the tip.", unit: "share of the blade", low: 0.05, high: 0.95, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", drawn: true, dial: { window: [0.05, 0.95], step: 0.15 } },
  { path: "/element/baseFullness", label: "base fullness", kind: "real", optional: false, meaning: "How fast the blade fills out above its stalk. Raising it draws the base in, so the leaf reads wedge-shaped rather than rounded.", unit: "-", low: 0.2, high: 8, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", drawn: true, dial: { window: [0.2, 8], step: 0.15 } },
  { path: "/element/tipSharpness", label: "tip sharpness", kind: "real", optional: false, meaning: "How fast the blade narrows toward its point. Raising it draws the tip out into a sharper point.", unit: "-", low: 0.02, high: 8, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", drawn: true, dial: { window: [0.02, 8], step: 1 } },
  { path: "/element/cup", label: "cup", kind: "real", optional: false, meaning: "How far the blade's margins lift out of its own plane, as a share of the half-width there. Raising it dishes the leaf more deeply along the midrib.", unit: "share of the half-width", low: -2, high: 2, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", dial: { window: [-2, 2], step: 0.5 } },
  { path: "/element/marginRoll", label: "margin roll", kind: "real", optional: false, meaning: "Outer margin curvature. Negative rolls under, positive turns inward above.", unit: "share", low: -1, high: 1, lowOpen: false, zero: false, applies: "`card` or shaft", reach: "mature", group: "leaves", dial: { window: [-1, 1], step: 0.15 } },
  { path: "/element/curl", label: "curl", kind: "real", optional: false, meaning: "How far the blade bends along its length, as a share of its length at the tip. Raising it curls the tip further out of the plane its base stands in.", unit: "share of the length", low: -2, high: 2, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", dial: { window: [-2, 2], step: 0.5 } },
  { path: "/element/lobeCount", label: "lobe count", kind: "count", optional: false, meaning: "Lobes along each margin; 0 is an entire margin. The most is what the mask still draws: 16 texels a lobe.", unit: "lobes", low: 0, high: 64, lowOpen: false, zero: false, applies: "`lobeDepth` zero", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 64], step: 1 } },
  { path: "/element/lobeDepth", label: "lobe depth", kind: "real", optional: false, meaning: "How far each sinus cuts toward the midrib, 0 to 1, and how deep the gaps between the main veins are where `palmate` spreads them. At zero the blade is whole, whatever the lobe count says; at one the main veins stand as separate rays.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lobeCount` and `palmate` zero", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/element/lobeBluntness", label: "lobe bluntness", kind: "real", optional: false, meaning: "How blunt the lobes end, the rays of a palmate leaf and the lobes along a midrib alike: 0 pointed, as a red oak's, 1 round, as a white oak's or a fig's.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lobeCount` or `lobeDepth` zero, and `palmate` zero", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/element/cordation", label: "cordation", kind: "real", optional: false, meaning: "How much of the blade's length lies behind the end of its stalk, in two lobes with a notch between them, as a lime's or a redbud's: its margin went on growing back past the stalk. At zero the blade begins where the stalk ends.", unit: "share", low: 0, high: 0.3, lowOpen: false, zero: false, applies: "`card` or needle", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 0.3], step: 0.03 } },
  { path: "/element/acumination", label: "acumination", kind: "real", optional: false, meaning: "How much of the blade's length its tip runs out in a narrow point, as a sacred fig's or a lime's: the tip went on growing after the blade beside it had stopped. It has no teeth. At zero the blade closes as `tipSharpness` says.", unit: "share", low: 0, high: 0.35, lowOpen: false, zero: false, applies: "`card`, needle or `palmate` one", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 0.35], step: 0.04 } },
  { path: "/element/palmate", label: "palmate", kind: "real", optional: false, meaning: "How far the blade is laid out about main veins that leave the stalk together, instead of along one midrib. `mainVeins` counts them and `lobeDepth` cuts between them.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`card` or needle", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/element/mainVeins", label: "main veins", kind: "real", optional: false, meaning: "The main veins that leave the stalk together, the middle one with them. Between two odd counts the last pair is part grown. They stand closer the more there are.", unit: "veins", low: 1, high: 11, lowOpen: false, zero: false, applies: "`palmate` zero", reach: "mature", group: "leaves", drawn: true, dial: { window: [1, 11], step: 1 } },
  { path: "/element/serrationDepth", label: "serration depth", kind: "real", optional: false, meaning: "Tooth depth as a fraction of the local margin allowance.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`card`, needle or zero `serrationCount`", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/element/serrationCount", label: "serration count", kind: "real", optional: false, meaning: "Teeth along one margin, dormant at zero.", unit: "teeth", low: 0, high: 96, lowOpen: false, zero: false, applies: "`card`, needle or zero `serrationDepth`", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 96], step: 4 } },
  { path: "/element/sectionRoundness", label: "section roundness", kind: "real", optional: false, meaning: "Flat blade at 0, four-sided shaft at 1, or its open lower half on a blade of two columns.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/element/scaleAppress", label: "scale appress", kind: "real", optional: false, meaning: "Morphs a free blade or needle into a broad-based, keeled, forward-appressed imbricate conifer scale or awl (0 dormant, 0.5 keeled awl, 1 tightly appressed overlapping scale with zero bare petiole gap). A shoot whose leaves close on it forks, fully from 0.25, where they are short enough to clothe a branch of it and its side buds open (`sideBudBreak`).", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "leaves", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/element/axialSegments", label: "axial segments", kind: "count", optional: false, meaning: "Sections along the blade. More sections smooth the carrier's curvature and increase the number of triangles per leaf.", unit: "sections", low: 2, high: 64, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "advanced", dial: { window: [2, 64], step: 8 } },
  { path: "/element/crossSegments", label: "cross segments", kind: "count", optional: false, meaning: "How many columns the blade is built from across its width. Raising it draws the section and the margins more smoothly, at more triangles per leaf. On a round needle two columns draw an open half shaft, its two sides and the keel below them; four or more close it all the way round.", unit: "columns", low: 2, high: 64, lowOpen: false, zero: false, applies: "`card`", reach: "mature", group: "advanced", dial: { window: [2, 64], step: 1 } },
  { path: "/element/card", label: "card", kind: "switch", optional: false, meaning: "A flat two-triangle card in place of the modelled blade: no outline, no cup or curl, no sections and no connector.", unit: "switch", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "leaves" },
  { path: "/material/fruitRed", label: "fruit red", kind: "real", optional: false, meaning: "Linear red reflectance of ripe skin.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/fruitGreen", label: "fruit green", kind: "real", optional: false, meaning: "Linear green reflectance of ripe skin.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/fruitBlue", label: "fruit blue", kind: "real", optional: false, meaning: "Linear blue reflectance of ripe skin.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/fruitRoughness", label: "fruit roughness", kind: "real", optional: false, meaning: "Ripe cuticle roughness from glossy to matte.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/barkRed", label: "bark red", kind: "real", optional: false, meaning: "The bark's own colour, a linear reflectance per channel, not a display (sRGB) value; every colour row is on this one scale (see the reference's header). Shipped barks run 0.017 (the beech's blue) to 0.78 (the birch's white). Raising a channel pushes mature bark toward that colour.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkGreen", label: "bark green", kind: "real", optional: false, meaning: "The green channel of `bark_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkBlue", label: "bark blue", kind: "real", optional: false, meaning: "The blue channel of `bark_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkRoughness", label: "bark roughness", kind: "real", optional: false, meaning: "How diffuse the bark is: 0 is a mirror, 1 is chalk.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/shootRed", label: "shoot red", kind: "real", optional: false, meaning: "The young wood's own colour, a linear reflectance per channel on the bark's scale, before its bark has formed. Wood thinner than `shoot_radius` takes it, and gives it up to the bark colour on a smoothstep of its radius by twice that; zero means no wood is young.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`shootRadius` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/shootGreen", label: "shoot green", kind: "real", optional: false, meaning: "The green channel of `shoot_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`shootRadius` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/shootBlue", label: "shoot blue", kind: "real", optional: false, meaning: "The blue channel of `shoot_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`shootRadius` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/shootRadius", label: "shoot radius", kind: "real", optional: false, meaning: "Metres. The radius below which wood is young.", unit: "m", low: 0, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 2], step: 0.015 } },
  { path: "/material/matureRed", label: "mature red", kind: "real", optional: false, meaning: "The old bark's own colour, the one thick or lower-bole wood takes. Wood takes it over the bark colour on a smoothstep of its radius from `mature_radius` to that plus `mature_span`, and yields it back to the upper bark colour over height from `upper_bark_height` to that plus `upper_bark_span`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`matureRadius` and `upperBarkHeight` both zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/matureGreen", label: "mature green", kind: "real", optional: false, meaning: "The green channel of `mature_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`matureRadius` and `upperBarkHeight` both zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/matureBlue", label: "mature blue", kind: "real", optional: false, meaning: "The blue channel of `mature_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`matureRadius` and `upperBarkHeight` both zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/matureFurrowStrength", label: "mature furrow strength", kind: "real", optional: false, meaning: "The furrow strength old bark takes in place of `furrow_strength`, over the same radius and height range as its colour: how deep it fissures.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`matureRadius` and `upperBarkHeight` both zero, or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/matureRadius", label: "mature radius", kind: "real", optional: false, meaning: "Metres. The radius at which bark starts to turn old; zero leaves radius-based maturation off.", unit: "m", low: 0, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 2], step: 0.015 } },
  { path: "/material/matureSpan", label: "mature span", kind: "real", optional: false, meaning: "Metres. How much further the radius grows before the bark is wholly old; zero turns it at once.", unit: "m", low: 0, high: 2, lowOpen: false, zero: false, applies: "`matureRadius` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 2], step: 0.015 } },
  { path: "/material/upperBarkHeight", label: "upper bark height", kind: "real", optional: false, meaning: "Metres. The height above the tree's foot where lower-bole mature bark starts giving way to upper bark (`bark` colour and `furrowStrength`); zero disables height-graded bark maturation.", unit: "m", low: 0, high: 100, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 100], step: 0.5 } },
  { path: "/material/upperBarkSpan", label: "upper bark span", kind: "real", optional: false, meaning: "Metres. How much higher along the trunk mature bark fades out over before wood takes the upper bark wholly; zero turns it at once.", unit: "m", low: 0, high: 100, lowOpen: false, zero: false, applies: "`upperBarkHeight` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 100], step: 0.5 } },
  { path: "/material/leafFrontRed", label: "leaf front red", kind: "real", optional: false, meaning: "The colour of a leaf's upper face, a linear reflectance per channel, not a display (sRGB) value. A dark broadleaf face is a few hundredths (the beech 0.021/0.016/0.007, the oak 0.021/0.048/0.021); shipped faces run 0.007 to 0.19. Raising a channel pushes the sunlit face toward it.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.02 } },
  { path: "/material/leafFrontGreen", label: "leaf front green", kind: "real", optional: false, meaning: "The green channel of `leaf_front_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/leafFrontBlue", label: "leaf front blue", kind: "real", optional: false, meaning: "The blue channel of `leaf_front_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.015 } },
  { path: "/material/leafBackRed", label: "leaf back red", kind: "real", optional: false, meaning: "The colour of a leaf's underside, a linear reflectance per channel on the upper face's scale (shipped: 0.011 to 0.28), shown wherever the eye sees the back of a blade. Raising a channel pushes that face toward it.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/leafBackGreen", label: "leaf back green", kind: "real", optional: false, meaning: "The green channel of `leaf_back_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.025 } },
  { path: "/material/leafBackBlue", label: "leaf back blue", kind: "real", optional: false, meaning: "The blue channel of `leaf_back_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.025 } },
  { path: "/material/leafDeadRed", label: "leaf dead red", kind: "real", optional: false, meaning: "The colour a leaf turns as it dies, a linear reflectance per channel on the leaf faces' scale, both faces alike: the dead fronds a rosette keeps below its living crown, and a leaf colouring in autumn before it falls (fn-270 R5c), which a tree drawn within its year moves toward. Raising a channel pushes either toward it.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no dead frond (`canopy.skirtFronds` zero) and no leaf that falls", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.05 } },
  { path: "/material/leafDeadGreen", label: "leaf dead green", kind: "real", optional: false, meaning: "The green channel of `leaf_dead_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no dead frond (`canopy.skirtFronds` zero) and no leaf that falls", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.05 } },
  { path: "/material/leafDeadBlue", label: "leaf dead blue", kind: "real", optional: false, meaning: "The blue channel of `leaf_dead_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no dead frond (`canopy.skirtFronds` zero) and no leaf that falls", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.05 } },
  { path: "/material/bloomFrontRed", label: "bloom front red", kind: "real", optional: false, meaning: "The colour of a petal's upper face, a linear albedo per channel, the same quantity as the leaf faces' and not a display (sRGB) value (fn-216, fn-234): the flowers' own, drawn by the leaf shader, and the colour the petal passes when lit from behind. A white petal is about 0.8 a channel and a gold one about 0.85/0.65/0.1.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomFrontGreen", label: "bloom front green", kind: "real", optional: false, meaning: "The green channel of `bloom_front_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomFrontBlue", label: "bloom front blue", kind: "real", optional: false, meaning: "The blue channel of `bloom_front_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomBackRed", label: "bloom back red", kind: "real", optional: false, meaning: "The colour of a petal's underside, a linear albedo per channel as `bloom_front_red` is (fn-216): the flowers' own, drawn by the leaf shader.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomBackGreen", label: "bloom back green", kind: "real", optional: false, meaning: "The green channel of `bloom_back_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomBackBlue", label: "bloom back blue", kind: "real", optional: false, meaning: "The blue channel of `bloom_back_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomEyeRed", label: "bloom eye red", kind: "real", optional: false, meaning: "A floret's eye: the colour its petals turn toward at their base, a linear reflectance on the petals' scale, and the stamens' colour.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `bloomEyeShare` zero", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomEyeGreen", label: "bloom eye green", kind: "real", optional: false, meaning: "The green channel of `bloom_eye_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `bloomEyeShare` zero", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomEyeBlue", label: "bloom eye blue", kind: "real", optional: false, meaning: "The blue channel of `bloom_eye_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `bloomEyeShare` zero", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/bloomEyeShare", label: "bloom eye share", kind: "real", optional: false, meaning: "How far up each petal from its base the eye reaches, as a share of the petal's length. Zero is no eye: the petal and its stamens are the petal's colour.", unit: "share of the petal", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers", drawn: true },
  { path: "/material/stalkRed", label: "stalk red", kind: "real", optional: false, meaning: "The colour of a flower's stalk, and of the stalk several flowers share, a linear reflectance per channel on the petals' scale. A fruit hangs from the same stalk, so it keeps the colour.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stalkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/stalkGreen", label: "stalk green", kind: "real", optional: false, meaning: "The green channel of `stalk_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stalkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/stalkBlue", label: "stalk blue", kind: "real", optional: false, meaning: "The blue channel of `stalk_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stalkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/cupRed", label: "cup red", kind: "real", optional: false, meaning: "The colour of the cup a stalk widens to under its flower, the calyx, a linear reflectance per channel as `stalk_red` is.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stalkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/cupGreen", label: "cup green", kind: "real", optional: false, meaning: "The green channel of `cup_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stalkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/cupBlue", label: "cup blue", kind: "real", optional: false, meaning: "The blue channel of `cup_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stalkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/stalkShare", label: "stalk share", kind: "real", optional: false, meaning: "How far a flower's stalk and its cup have turned from young wood's colour (`shoot_red`) to their own. At zero both are the shoot's.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "bark", drawn: true },
  { path: "/material/leafFormVariation", label: "leaf form variation", kind: "real", optional: false, meaning: "Individual differences in blade expansion and folding during growth.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/leafChromaVariation", label: "leaf chroma variation", kind: "real", optional: false, meaning: "Pigment variation with leaf maturation and exposure to open sky.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/hueRangeLow", label: "hue range low", kind: "real", optional: false, meaning: "The hue offsets one leaf may take, as a fraction of the colour circle.", unit: "-", low: -0.5, high: 0.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [-0.5, 0], step: 0.0025 } },
  { path: "/material/hueRangeHigh", label: "hue range high", kind: "real", optional: false, meaning: "The upper end of the hue offsets `hue_range_low` opens.", unit: "-", low: -0.5, high: 0.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 0.5], step: 0.0025 } },
  { path: "/material/brightnessRangeLow", label: "brightness range low", kind: "real", optional: false, meaning: "The brightness offsets one leaf may take, about no change at all.", unit: "-", low: -1, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 0], step: 0.015 } },
  { path: "/material/brightnessRangeHigh", label: "brightness range high", kind: "real", optional: false, meaning: "The upper end of the brightness offsets `brightness_range_low` opens.", unit: "-", low: -1, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.015 } },
  { path: "/material/interiorDarkening", label: "interior darkening", kind: "real", optional: false, meaning: "How far a leaf deep inside the crown is darkened towards a shaded mass.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/ridgeScale", label: "ridge scale", kind: "real", optional: false, meaning: "Circumferential ridge spacing in metres; zero disables relief.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.02 } },
  { path: "/material/plateScale", label: "plate scale", kind: "real", optional: false, meaning: "Axial scale control in metres; spacing is bounded to 1.5–2 ridge widths. Larger ratios lengthen and deepen furrows; zero omits breaks.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/furrowStrength", label: "furrow strength", kind: "real", optional: false, meaning: "Furrow width and depth together; zero leaves tightly packed scales.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/roughnessDetail", label: "roughness detail", kind: "real", optional: false, meaning: "Roughness variation about the base value, clamped to 0..1.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/veinScale", label: "vein scale", kind: "real", optional: false, meaning: "Secondary vein pairs per blade, continuously interpolated.", unit: "-", low: 0, high: 32, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 32], step: 0.5 } },
  { path: "/material/veinContrast", label: "vein contrast", kind: "real", optional: false, meaning: "How far the veins are lightened and the blade between them darkened. Raising it makes the venation read more sharply.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/transmissionStrength", label: "transmission strength", kind: "real", optional: false, meaning: "How brightly a backlit leaf glows with the light that came through it. Raising it lifts that glow.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/transmissionRed", label: "transmission red", kind: "real", optional: false, meaning: "Linear transmission tint, in 0..1 per channel.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`transmissionStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/transmissionGreen", label: "transmission green", kind: "real", optional: false, meaning: "The green channel of `transmission_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`transmissionStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/transmissionBlue", label: "transmission blue", kind: "real", optional: false, meaning: "The blue channel of `transmission_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`transmissionStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.01 } },
  { path: "/material/thickness", label: "thickness", kind: "real", optional: false, meaning: "Optical thickness: attenuation is exp(-thickness).", unit: "-", low: 0, high: 8, lowOpen: false, zero: false, applies: "`transmissionStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 8], step: 1 } },
  { path: "/material/fissureRed", label: "fissure red", kind: "real", optional: false, meaning: "The tint carried by the floors of the bark's furrows, as an offset per channel, and how far it is laid over the bark colour there.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`fissureStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.25 } },
  { path: "/material/fissureGreen", label: "fissure green", kind: "real", optional: false, meaning: "The green channel of `fissure_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`fissureStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.25 } },
  { path: "/material/fissureBlue", label: "fissure blue", kind: "real", optional: false, meaning: "The blue channel of `fissure_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`fissureStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.25 } },
  { path: "/material/fissureStrength", label: "fissure strength", kind: "real", optional: false, meaning: "How far `fissure_red`'s tint is laid over the bark colour in the furrows.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/crestRed", label: "crest red", kind: "real", optional: false, meaning: "The tint carried by the crests of the bark's ridges, as an offset per channel, and how far it is laid over the bark colour there.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`crestStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.025 } },
  { path: "/material/crestGreen", label: "crest green", kind: "real", optional: false, meaning: "The green channel of `crest_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`crestStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.025 } },
  { path: "/material/crestBlue", label: "crest blue", kind: "real", optional: false, meaning: "The blue channel of `crest_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`crestStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.025 } },
  { path: "/material/crestStrength", label: "crest strength", kind: "real", optional: false, meaning: "How far `crest_red`'s tint is laid over the bark colour on the crests.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkMottleScale", label: "bark mottle scale", kind: "real", optional: false, meaning: "The size of the blotches in the bark's mottling, and how far they lighten and darken its colour. A scale of zero leaves none.", unit: "-", low: 0, high: 8, lowOpen: false, zero: false, applies: "`barkMottleStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 8], step: 1 } },
  { path: "/material/barkMottleStrength", label: "bark mottle strength", kind: "real", optional: false, meaning: "How far the blotches `bark_mottle_scale` sizes lighten and darken the bark.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkMottleScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/cavityStrength", label: "cavity strength", kind: "real", optional: false, meaning: "How far the hollows of the bark - furrow floors and the sockets where a limb joins - are darkened. Raising it sinks them deeper.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/bladeMottleScale", label: "blade mottle scale", kind: "real", optional: false, meaning: "The size of the blotches in a leaf's mottling, and how far they vary its colour. A scale of zero leaves none.", unit: "-", low: 0, high: 32, lowOpen: false, zero: false, applies: "`bladeMottleStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 32], step: 2 } },
  { path: "/material/bladeMottleStrength", label: "blade mottle strength", kind: "real", optional: false, meaning: "How far the blotches `blade_mottle_scale` sizes vary a leaf's colour.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`bladeMottleScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/marginWidth", label: "margin width", kind: "real", optional: false, meaning: "How wide a band along the leaf's edge takes the margin colour, as a share of the leaf set in leaf space, and what that colour is as an offset per channel. Raising the width broadens the rim around every leaf; a leaf under a pixel takes the band's area share.", unit: "-", low: 0, high: 0.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 0.5], step: 0.1 } },
  { path: "/material/marginRed", label: "margin red", kind: "real", optional: false, meaning: "The margin colour's red channel, as an offset; `margin_width` sets its band.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`marginWidth` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.01 } },
  { path: "/material/marginGreen", label: "margin green", kind: "real", optional: false, meaning: "The margin colour's green channel, as an offset; `margin_width` sets its band.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`marginWidth` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.015 } },
  { path: "/material/marginBlue", label: "margin blue", kind: "real", optional: false, meaning: "The margin colour's blue channel, as an offset; `margin_width` sets its band.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`marginWidth` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.0025 } },
  { path: "/material/cuticleGloss", label: "cuticle gloss", kind: "real", optional: false, meaning: "How tight the highlight on a leaf's upper face is. Raising it draws the glint into a smaller, glossier spot.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/leafBackPubescence", label: "leaf back pubescence", kind: "real", optional: false, meaning: "Density of the felted hairs on a leaf's lower epidermis.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/skyOcclusionStrength", label: "sky occlusion strength", kind: "real", optional: false, meaning: "How much of the sky is withheld from bark and leaves the deeper they sit in the crown. Raising it darkens the crown's interior.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/plateCellScale", label: "plate cell scale", kind: "real", optional: false, meaning: "Circumferential size of one bark plate in metres, before girth scales it. Zero leaves the field the ridges it has always been.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.02 } },
  { path: "/material/plateStretch", label: "plate stretch", kind: "real", optional: false, meaning: "How much longer a plate runs than it is wide: nought is as long as it is wide, one is twice as long. The furrows between the plates are spaced by it along the wood, on bark that peels and bark that does not. On bark without ridges it still spaces the fine texture.", unit: "-", low: 0, high: 16, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 16], step: 2.5 } },
  { path: "/material/plateDome", label: "plate dome", kind: "real", optional: false, meaning: "How far a plate's face rises from its own edge towards its middle. At zero a plate's face lies flat, and any rise starts the doming.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`plateCellScale` or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/plateEdgeLift", label: "plate edge lift", kind: "real", optional: false, meaning: "How far a plate's rim stands off the furrow it borders: the scale that lifts rather than the plate that sits flat. At zero a plate's rim lies flush with its furrow, and any rise starts the lift.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`plateCellScale` or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/plateFurrowWidth", label: "plate furrow width", kind: "real", optional: false, meaning: "How wide the flat floor of a furrow is cut, as a fraction of a plate's own width, so a bigger plate carries a wider furrow off one row. Zero leaves the hairline the network has always cut between two faces.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`plateCellScale` or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/plateEdgeShape", label: "plate edge shape", kind: "real", optional: false, meaning: "Blend from rounded plate edges to narrow chipped scales; independent of lichen/lenticel/peel.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/plateIdentity", label: "plate identity", kind: "real", optional: false, meaning: "How much of its own a plate keeps: how proud it stands, how it leans, and the value and cast it holds against its neighbours. At zero every plate stands and reads exactly like its neighbours, and any rise starts the difference.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`plateCellScale` or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/weatheringStrength", label: "weathering strength", kind: "real", optional: false, meaning: "How far a weathered face is greyed and tinted against a fresh furrow. At zero no face is weathered at all, and any rise starts the greying.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/weatheringRed", label: "weathering red", kind: "real", optional: false, meaning: "The tint a weathered face takes, as an offset per channel; how far it is laid on is `weathering_strength` above.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`weatheringStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.005 } },
  { path: "/material/weatheringGreen", label: "weathering green", kind: "real", optional: false, meaning: "The green channel of `weathering_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`weatheringStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.01 } },
  { path: "/material/weatheringBlue", label: "weathering blue", kind: "real", optional: false, meaning: "The blue channel of `weathering_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`weatheringStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.01 } },
  { path: "/material/orientationStrength", label: "orientation strength", kind: "real", optional: false, meaning: "How far the side away from the sun and the foot of the trunk take a colour of their own - what damp growth would look like, not what it is. At zero the shaded side and the foot take no colour of their own, and any rise starts it.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/orientationRed", label: "orientation red", kind: "real", optional: false, meaning: "The tint that damp side takes, as an offset per channel; how far it is laid on is `orientation_strength` above.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`orientationStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.02 } },
  { path: "/material/orientationGreen", label: "orientation green", kind: "real", optional: false, meaning: "The green channel of `orientation_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`orientationStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.01 } },
  { path: "/material/orientationBlue", label: "orientation blue", kind: "real", optional: false, meaning: "The blue channel of `orientation_red`.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`orientationStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.05 } },
  { path: "/material/directionalOcclusion", label: "directional occlusion", kind: "real", optional: false, meaning: "How far a furrow floor is darkened by its own crest standing between it and the sun. Zero leaves the sun on both sides of every furrow alike.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/depthStrength", label: "depth strength", kind: "real", optional: false, meaning: "How far the relief is given depth beyond the shaded normal. At zero the relief is given no depth beyond that normal, and any rise starts it.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/canopyNormal", label: "canopy normal", kind: "real", optional: false, meaning: "How far a leaf is lit as part of its crown rather than as a lone card: its lighting normal bends from the blade's toward the crown's outward direction at its placement, so the sunward shell of the mass is lit whichever way its blades turn. Zero lights the blade alone.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lightWrap", label: "light wrap", kind: "real", optional: false, meaning: "How far the leaf's sunlight wraps past the terminator, as a fraction of a right angle's cosine; a face square to the sun takes what it always took. Zero is the plain cosine.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/diffuseTransmission", label: "diffuse transmission", kind: "real", optional: false, meaning: "The share of the blade's transmission that leaves it diffusely, as a thin leaf's does, rather than on the forward lobe toward the sun; the diffuse share also carries the sky through the blade. Zero is the lobe.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/leafSheen", label: "leaf sheen", kind: "real", optional: false, meaning: "The cuticle's reflectance of the sky at normal incidence, rising to the whole sky at grazing by Schlick's Fresnel; zero reflects no sky.", unit: "-", low: 0, high: 0.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 0.5], step: 0.1 } },
  { path: "/material/crownShade", label: "crown shade", kind: "real", optional: false, meaning: "How strongly volumetric canopy sky occlusion darkens sheltered leaves - the sky over them, behind them and in their sheen - falling back to crown-radius attenuation on synthetic crowns without volumetric `sky_visibility`. Zero sees the sky through the mass.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lichenScale", label: "lichen scale", kind: "real", optional: false, meaning: "Smooth bark's lichen: the size in metres of the cells its patches are scattered over. Zero leaves no patch anywhere.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lichenStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.01 } },
  { path: "/material/lichenCoverage", label: "lichen coverage", kind: "real", optional: false, meaning: "The share of those cells that hold a patch.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lichenStrength` or `lichenScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lichenRed", label: "lichen red", kind: "real", optional: false, meaning: "A patch's own colour, a linear reflectance like the bark's.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lichenStrength` or `lichenScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lichenGreen", label: "lichen green", kind: "real", optional: false, meaning: "The green channel of `lichen_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lichenStrength` or `lichenScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lichenBlue", label: "lichen blue", kind: "real", optional: false, meaning: "The blue channel of `lichen_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lichenStrength` or `lichenScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lichenStrength", label: "lichen strength", kind: "real", optional: false, meaning: "How far a patch covers the bark with that colour.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lichenScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkMoss", label: "bark moss", kind: "real", optional: false, meaning: "How readily moss grows on this bark where the plant lives: 0 is none (a dry, sunny site, or bark that sheds), 0.5 a light green foot, 1 a thick cover (a damp, shaded site). A family that does not state it has 0.5. Moss keeps to the lower trunk and thickens on its shaded side, on upward faces and in the valleys between roots.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkRoughness` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lenticelDensity", label: "lenticel density", kind: "real", optional: false, meaning: "Rows of lenticel dashes per metre along the wood.", unit: "-", low: 0, high: 400, lowOpen: false, zero: false, applies: "`lenticelStrength` or `lenticelLength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 400], step: 5 } },
  { path: "/material/lenticelLength", label: "lenticel length", kind: "real", optional: false, meaning: "The longest dash across the wood, in metres; the shortest is under half.", unit: "m", low: 0, high: 0.5, lowOpen: false, zero: false, applies: "`lenticelStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 0.5], step: 0.1 } },
  { path: "/material/lenticelStrength", label: "lenticel strength", kind: "real", optional: false, meaning: "How far a dash shows: its tint, and the shallow groove it cuts.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`lenticelLength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/lenticelTint", label: "lenticel tint", kind: "real", optional: false, meaning: "A dash's value against the bark it marks: -1 is black, 0 no change.", unit: "-", low: -1, high: 1, lowOpen: false, zero: false, applies: "`lenticelStrength` or `lenticelLength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [-1, 1], step: 0.25 } },
  { path: "/material/peelCurl", label: "peel curl", kind: "real", optional: false, meaning: "How far the plate network's strips curl away: they stretch across the wood into bands, lift at their lower edge, and this share of them has peeled off to show the inner bark. What `bark_shedding` sheds takes the strips' place, as paper that lifts by this much; at zero the skin is not papery and it comes off in flakes.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/peelRed", label: "peel red", kind: "real", optional: false, meaning: "The inner bark a peeled strip leaves showing, a linear reflectance like the bark's.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/peelGreen", label: "peel green", kind: "real", optional: false, meaning: "The green channel of `peel_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/peelBlue", label: "peel blue", kind: "real", optional: false, meaning: "The blue channel of `peel_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/innerBarkRed", label: "inner bark red", kind: "real", optional: false, meaning: "Linear red reflectance of exposed inner periderm/cork tissue along deep unweathered fissure walls and fresh cross-cracks.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`innerBarkExposure` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/innerBarkGreen", label: "inner bark green", kind: "real", optional: false, meaning: "Linear green reflectance of exposed inner periderm/cork tissue.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`innerBarkExposure` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/innerBarkBlue", label: "inner bark blue", kind: "real", optional: false, meaning: "Linear blue reflectance of exposed inner periderm/cork tissue.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`innerBarkExposure` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/innerBarkExposure", label: "inner bark exposure", kind: "real", optional: false, meaning: "How strongly deep unweathered fissure walls and fresh cross-cracks expose inner periderm/cork tissue; zero leaves inner stratification dormant.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkFibre", label: "bark fibre", kind: "real", optional: false, meaning: "The share of the outer bark that is sheets of long phloem fibre. Such bark tears along the grain as the stem swells and comes off in long flat strips that lift at an edge, where bark without it breaks into plates. It tears less the more the bark is a thin papery skin, with lenticels or peeling curls: that has no fibrous layer under it.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`ridgeScale` zero, or bark that is all lenticels (`lenticelStrength`) or papery peel (`peelCurl`)", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.2 } },
  { path: "/material/barkShedding", label: "bark shedding", kind: "real", optional: false, meaning: "How readily the outer bark lets go where the stem has stretched it and it has aged. It comes off in whole flakes, each in a year of its own, and the older a bare patch is, the darker it is. A skin that curls (`peel_curl`) is shed as paper. Where furrows cut bark that sheds and does not curl, their walls show the thin layers the flakes come from.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/peelEarlyRed", label: "peel early red", kind: "real", optional: false, meaning: "Red reflectance of exposed bark during early oxidation.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/peelEarlyGreen", label: "peel early green", kind: "real", optional: false, meaning: "Green reflectance of exposed bark during early oxidation.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/peelEarlyBlue", label: "peel early blue", kind: "real", optional: false, meaning: "Blue reflectance of exposed bark during early oxidation.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/peelLateRed", label: "peel late red", kind: "real", optional: false, meaning: "Red reflectance of exposed bark during late oxidation.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/peelLateGreen", label: "peel late green", kind: "real", optional: false, meaning: "Green reflectance of exposed bark during late oxidation.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/peelLateBlue", label: "peel late blue", kind: "real", optional: false, meaning: "Blue reflectance of exposed bark during late oxidation.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.1 } },
  { path: "/material/lobeShade", label: "lobe shade", kind: "real", optional: false, meaning: "How much of the sky and of what passes through the blade a leaf loses to the leaves of its own lobe standing over it, read from the crown's own placements rather than from one smooth ellipsoid: a lobe's face is lit and what hangs under it falls into its shade. Zero sees none of it.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkReflectance", label: "bark reflectance", kind: "real", optional: false, meaning: "What the bark mirrors of the sun at normal incidence, the foot of its one highlight by Schlick's Fresnel: 0.04 is a dielectric. What the highlight mirrors is taken from the diffuse; zero mirrors none.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/leafReflectance", label: "leaf reflectance", kind: "real", optional: false, meaning: "The same for the cuticle on the blade's front face; the highlight's width follows `cuticle_gloss`.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/barkGrainScale", label: "bark grain scale", kind: "real", optional: false, meaning: "A grain below the relief: the size in metres of its cells. Zero leaves the bark smooth between the relief's features.", unit: "m", low: 0, high: 0.05, lowOpen: false, zero: false, applies: "`barkGrainStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 0.05], step: 0.0005 } },
  { path: "/material/barkGrainStrength", label: "bark grain strength", kind: "real", optional: false, meaning: "How far the grain varies the bark's colour and tilts its normal.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`barkGrainScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/bladeGrainScale", label: "blade grain scale", kind: "real", optional: false, meaning: "The blade's cell grain, in cells per blade length; zero is none.", unit: "-", low: 0, high: 256, lowOpen: false, zero: false, applies: "`bladeGrainStrength` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 256], step: 20 } },
  { path: "/material/bladeGrainStrength", label: "blade grain strength", kind: "real", optional: false, meaning: "How far that grain varies the blade's colour and tilts its normal.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`bladeGrainScale` zero", reach: "mature", group: "bark", drawn: true, dial: { window: [0, 1], step: 0.15 } },
  { path: "/material/sapwoodRed", label: "sapwood red", kind: "real", optional: false, meaning: "The living outer wood where a saw went through it, freshly cut.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/sapwoodGreen", label: "sapwood green", kind: "real", optional: false, meaning: "The green channel of `sapwood_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/sapwoodBlue", label: "sapwood blue", kind: "real", optional: false, meaning: "The blue channel of `sapwood_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/heartwoodRed", label: "heartwood red", kind: "real", optional: false, meaning: "The dead inner wood, inside the sapwood the tree kept alive when it was cut. A species that forms no coloured heart has the sapwood's colour here.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or all of it sapwood", reach: "mature", group: "bark", drawn: true },
  { path: "/material/heartwoodGreen", label: "heartwood green", kind: "real", optional: false, meaning: "The green channel of `heartwood_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or all of it sapwood", reach: "mature", group: "bark", drawn: true },
  { path: "/material/heartwoodBlue", label: "heartwood blue", kind: "real", optional: false, meaning: "The blue channel of `heartwood_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or all of it sapwood", reach: "mature", group: "bark", drawn: true },
  { path: "/material/latewoodDarkness", label: "latewood darkness", kind: "real", optional: false, meaning: "How much darker the wood a year ends with is than the rest of its ring. At zero the rings do not show.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/latewoodShare", label: "latewood share", kind: "real", optional: false, meaning: "The share of each ring that is latewood.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or `latewoodDarkness` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/ringPores", label: "ring pores", kind: "real", optional: false, meaning: "How far the wide vessels stand together where each ring begins: 0 in diffuse-porous wood and conifers, 1 in ring-porous wood.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/woodRays", label: "wood rays", kind: "real", optional: false, meaning: "How plainly the rays show as pale lines from pith to bark.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/pithRadius", label: "pith radius", kind: "real", optional: false, meaning: "The pith's radius.", unit: "m", low: 0, high: 0.05, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/material/bastRed", label: "bast red", kind: "real", optional: false, meaning: "The living inner bark, which rings the wood on a fresh cut.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or `cutBarkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/bastGreen", label: "bast green", kind: "real", optional: false, meaning: "The green channel of `bast_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or `cutBarkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/bastBlue", label: "bast blue", kind: "real", optional: false, meaning: "The blue channel of `bast_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "no cut, or `cutBarkShare` zero", reach: "mature", group: "bark", drawn: true },
  { path: "/material/cutBarkShare", label: "cut bark share", kind: "real", optional: false, meaning: "The bark's share of the radius on a cut.", unit: "share", low: 0, high: 0.5, lowOpen: false, zero: false, applies: "no cut", reach: "mature", group: "bark", drawn: true },
  { path: "/bloom/flowering", label: "flowering", kind: "real", optional: false, meaning: "Propensity for a leafy shoot to flower. Enabled age overrides take precedence.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "enabled flowering ages, or neither shoots nor fronds", reach: "mature", group: "flowers" },
  { path: "/bloom/axillaryShare", label: "axillary share", kind: "real", optional: false, meaning: "How strongly flower buds develop in distal leaf axils instead of at shoot tips. A crown of fronds has no other place for them.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/oldWoodFlowering", label: "old wood flowering", kind: "real", optional: false, meaning: "Surviving buds on aging wood that can initiate flowers.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no surviving buds", reach: "mature", group: "flowers" },
  { path: "/bloom/lateralFlowering", label: "lateral flowering", kind: "real", optional: false, meaning: "Propensity for an unspent side bud on young wood to open as a flower cluster, as a cherry flowers along last summer's shoots.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no surviving buds", reach: "mature", group: "flowers" },
  { path: "/bloom/fruitSet", label: "fruit set", kind: "real", optional: false, meaning: "Propensity for a floret to retain its ovary after flowering.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/ovaryExpansion", label: "ovary expansion", kind: "real", optional: false, meaning: "Radial ovary expansion in petal lengths.", unit: "petal lengths", low: 0, high: 12, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/axialExpansion", label: "axial expansion", kind: "real", optional: false, meaning: "Axial growth relative to radial ovary expansion.", unit: "ratio", low: 0.25, high: 4, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/ovaryElongation", label: "ovary elongation", kind: "real", optional: false, meaning: "How much longer a fruit grows between its two ends once it is as wide as it gets, in its own half widths: a pod's length. The ends keep their shape and the sides between them run on.", unit: "half widths", low: 0, high: 80, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/ovaryFlattening", label: "ovary flattening", kind: "real", optional: false, meaning: "How much less a fruit grows through its thickness than across, as a share: at zero it is round, at 0.9 a flat pod or an elm's seed.", unit: "share", low: 0, high: 0.98, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/wing", label: "wing", kind: "real", optional: false, meaning: "How far the margin of a fruit's wall grows out into a thin wing, in the fruit's own half widths. Zero grows none.", unit: "half widths", low: 0, high: 20, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/wingAt", label: "wing at", kind: "real", optional: false, meaning: "Where round the fruit its wing grows most: 0 at the tip as an ash's, 90 at both sides, 180 at the stalk.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "no fruit set, or `wing` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/wingSpread", label: "wing spread", kind: "real", optional: false, meaning: "How far round the fruit its wing reaches from there: a small share is a blade, one goes all the way round as an elm's.", unit: "share", low: 0.1, high: 1, lowOpen: false, zero: false, applies: "no fruit set, or `wing` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/wingAsymmetry", label: "wing asymmetry", kind: "real", optional: false, meaning: "How much less the wing grows on one side of the fruit than on the other: at one, on one side alone.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no fruit set, or `wing` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/carpels", label: "carpels", kind: "real", optional: false, meaning: "Parts an ovary grows in: at two each makes a fruit of its own, joined at the stalk as a maple's keys. The fraction is the second one's size.", unit: "parts", low: 1, high: 2, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/carpelSpread", label: "carpel spread", kind: "real", optional: false, meaning: "The degrees between an ovary's two parts: at zero they stand side by side, at 180 they point away from each other.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "no fruit set, or `carpels` one", reach: "mature", group: "flowers" },
  { path: "/bloom/fruitRipening", label: "fruit ripening", kind: "real", optional: false, meaning: "How long a fruit takes to ripen once its flower fades, as a share of the time to the next year's flower: a cherry's 0.15, an apple's 0.4.", unit: "share of the year", low: 0.05, high: 0.95, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/fruitHang", label: "fruit hang", kind: "real", optional: false, meaning: "How long a ripe fruit hangs, as a share of the same time. It begins to go halfway, and is gone when the next year's flower opens.", unit: "share of the year", low: 0.04, high: 0.95, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/displayPhase", label: "display phase", kind: "real", optional: false, meaning: "Annual phase at whole ages, from midwinter through summer at 0.5.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "flowers" },
  { path: "/bloom/budburst", label: "budburst", kind: "real", optional: false, meaning: "Annual phase when expanding leaves emerge from their buds.", unit: "share", low: 0.12, high: 0.38, lowOpen: false, zero: false, applies: "", reach: "mature", group: "flowers" },
  { path: "/bloom/senescence", label: "senescence", kind: "real", optional: false, meaning: "Annual onset of chlorophyll breakdown.", unit: "share", low: 0.5, high: 0.8, lowOpen: false, zero: false, applies: "", reach: "mature", group: "flowers" },
  { path: "/bloom/senescenceDuration", label: "senescence duration", kind: "real", optional: false, meaning: "Years from first autumn colour to complete leaf fall.", unit: "share", low: 0.04, high: 0.2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "flowers" },
  { path: "/bloom/anthocyanin", label: "anthocyanin", kind: "real", optional: false, meaning: "Propensity for exposed leaves to accumulate red autumn pigment.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "flowers", drawn: true },
  { path: "/bloom/seasonAdvance", label: "season advance", kind: "real", optional: false, meaning: "Advance from the display phase around the annual cycle.", unit: "years", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "flowers" },
  { path: "/bloom/florets", label: "florets", kind: "real", optional: false, meaning: "Florets on one inflorescence. The fractional part is the last floret's size, so a walk across counts grows one in by degree.", unit: "florets", low: 1, high: Infinity, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/rachis", label: "rachis", kind: "real", optional: false, meaning: "Metres of the inflorescence's axis the florets stand along: zero is a cluster at the node, a few centimetres a raceme or catkin. A Mexican fan palm's grows to 3.6 m and a California fan palm's to 5 m.", unit: "m", low: 0, high: 5, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/peduncle", label: "peduncle", kind: "real", optional: false, meaning: "How much of the axis is bare before its first stalk, as a share: a date palm's fruit hangs clear of the crown at the end of it.", unit: "share of the axis", low: 0, high: 0.95, lowOpen: false, zero: false, applies: "no flowering, or `rachis` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/axilDelay", label: "axil delay", kind: "real", optional: false, meaning: "How old a frond is when the cluster in its axil may flower, as a share of a frond's life; it opens in the next flowering window. The share may pass 1: below it the clusters stand among the living fronds, above it below them, as a royal palm's do.", unit: "share of a frond's life", low: 0, high: 3, lowOpen: false, zero: false, applies: "no flowering, or `axillaryShare` or `rosetteFronds` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/droop", label: "droop", kind: "real", optional: false, meaning: "How the axis turns from the bud's side as it grows: 1 hangs straight down, -1 stands up as a candle, 0 holds the side.", unit: "share", low: -1, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/pedicel", label: "pedicel", kind: "real", optional: false, meaning: "Metres of stalk between the axis and each floret: a Mexican fan palm's longest side stalk is 1.8 m.", unit: "m", low: 0, high: 2, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/pedicelWidth", label: "pedicel width", kind: "real", optional: false, meaning: "A stalk's thickness in metres. Under the flower it widens to three times this, the cup its petals stand on.", unit: "m", low: 0.00001, high: 0.02, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/pedicelVariation", label: "pedicel variation", kind: "real", optional: false, meaning: "How much shorter than `pedicel` the shortest stalk of a cluster may grow, as a share: each takes its own length between the two.", unit: "share", low: 0, high: 0.9, lowOpen: false, zero: false, applies: "no flowering, or `pedicel` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/spread", label: "spread", kind: "real", optional: false, meaning: "The degrees a floret's stalk leaves the axis: small packs a spike, ninety spreads a raceme, more fans a cluster back.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/spreadVariation", label: "spread variation", kind: "real", optional: false, meaning: "How far each stalk of a cluster takes an angle of its own. At zero all leave at `spread`, as the spokes of a wheel. At one they fill the cone inside it, the first to open outermost, and lean apart until their petals stand clear of one another.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/stalkBranching", label: "stalk branching", kind: "real", optional: false, meaning: "How readily a side stalk of a flower cluster forks into smaller stalks before it flowers: a bud of little vigour grows from its stronger neighbour's stalk instead of from the axis, as in rowan, elder and mango. The cluster keeps its number of flowers; those on one stalk draw together.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `pedicel` or `spread` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/taper", label: "taper", kind: "real", optional: false, meaning: "How much smaller the floret at the axis's tip is than the one at its base, as a share.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petals", label: "petals", kind: "real", optional: false, meaning: "Petals on a floret, turned evenly about it by the count. The fractional part is the last petal's size (host decision 4), so a walk across counts changes a flower by degree.", unit: "petals", low: 1, high: 12, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/open", label: "open", kind: "real", optional: false, meaning: "The degrees a petal opens from the floret's axis: a bud near zero, an open blossom near ninety.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petalLength", label: "petal length", kind: "real", optional: false, meaning: "A petal's length in metres.", unit: "m", low: 0.0001, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petalWidth", label: "petal width", kind: "real", optional: false, meaning: "A petal's greatest width in metres.", unit: "m", low: 0.0001, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petalWidest", label: "petal widest", kind: "real", optional: false, meaning: "Where a petal is widest, as a share from its base to its tip.", unit: "share of the petal", low: 0.05, high: 0.95, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petalCup", label: "petal cup", kind: "real", optional: false, meaning: "How far a petal's margins lift out of its plane, as a share of its half-width: a cupped blossom.", unit: "share of the half-width", low: -2, high: 2, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petalCurl", label: "petal curl", kind: "real", optional: false, meaning: "How far a petal bends along its length, as a share of its length at the tip: positive turns the tip out, away from the floret's axis, so a narrow-opened floret flares into a horn's mouth.", unit: "share of the length", low: -2, high: 2, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/petalNotch", label: "petal notch", kind: "real", optional: false, meaning: "Depth of the central cleft between two rounded petal shoulders. At zero the petal ends in its original point.", unit: "share of the petal length", low: 0, high: 0.5, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/corollaFusion", label: "corolla fusion", kind: "real", optional: false, meaning: "Share of petal length whose margins grow together into a tube.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/bilateralSymmetry", label: "bilateral symmetry", kind: "real", optional: false, meaning: "How strongly upper lobes stand upright and lower lobes spread.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/lowerLipScale", label: "lower lip scale", kind: "real", optional: false, meaning: "Relative growth of the lower lip, weighted by bilateral symmetry.", unit: "share", low: -0.5, high: 1.5, lowOpen: false, zero: false, applies: "no flowering, or bilateral symmetry zero", reach: "mature", group: "flowers" },
  { path: "/bloom/stamens", label: "stamens", kind: "real", optional: false, meaning: "Stamens in a floret, a ring of filaments standing up inside its petals. The fractional part is the last stamen's size, so a walk across counts grows one in by degree; zero is none.", unit: "stamens", low: 0, high: 64, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/stamenLength", label: "stamen length", kind: "real", optional: false, meaning: "A stamen's length in metres, from the floret's centre.", unit: "m", low: 0.0001, high: 0.1, lowOpen: false, zero: false, applies: "no flowering, or `stamens` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/stamenWidth", label: "stamen width", kind: "real", optional: false, meaning: "A stamen's width in metres.", unit: "m", low: 0.00001, high: 0.05, lowOpen: false, zero: false, applies: "no flowering, or `stamens` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/petalody", label: "petalody", kind: "real", optional: false, meaning: "The share of a flower's stamens that have grown into petals, as in the double flowers of gardens. They leave the stamens' ring and stand in rings of their own inside the first petals, each smaller and more upright than the one round it.", unit: "share of the stamens", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering, or `stamens` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/axisGrowth", label: "axis growth", kind: "real", optional: false, meaning: "Share of its fruit's length a flower's inner petals stand along, in one spiral up its axis. At nought they all stand in one place. A cone's fruit is its thin core. Its radius is `petalLength` times `ovaryExpansion`: more than about half of `stamenLength`, and the core hides the scales.", unit: "share of the fruit's length", low: 0, high: 1, lowOpen: false, zero: false, applies: "no fruit set, or `stamens` or `petalody` zero", reach: "mature", group: "flowers" },
  { path: "/bloom/persistence", label: "persistence", kind: "real", optional: false, meaning: "How long a flower's inner petals stay: up to one, for that share of the fruit's time, growing with it as a cone's scales do. They are then as large as `stamenLength` and `stamenWidth` say. Past one, the fruit itself stays that many years: it stands on the limbs' ends, for twigs are shed, on all of them from two years on.", unit: "years", low: 0, high: 30, lowOpen: false, zero: false, applies: "no fruit set", reach: "mature", group: "flowers" },
  { path: "/bloom/scatter", label: "scatter", kind: "real", optional: false, meaning: "How far a floret's size varies from one to the next, as a share.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/opens", label: "opens", kind: "real", optional: false, meaning: "Where in the year the flowering window opens, as a share of the year from its start.", unit: "share of the year", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/lasts", label: "lasts", kind: "real", optional: false, meaning: "How long the window lasts, as a share of the year. A floret grows in and shrinks out inside it; zero flowers never.", unit: "share of the year", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/bloom/stagger", label: "stagger", kind: "real", optional: false, meaning: "The share of the window the florets' openings are spread over: zero opens every floret at once.", unit: "share of the window", low: 0, high: 1, lowOpen: false, zero: false, applies: "no flowering", reach: "mature", group: "flowers" },
  { path: "/supernatural/enabled", label: "enabled", kind: "switch", optional: false, meaning: "Whether the legendary traits act. Off, the group reads as none: the scale is one, the reflectances zero and every override leaves its natural row as it is.", unit: "switch", low: 0, high: 1, lowOpen: false, zero: false, applies: "every other `/supernatural` row unset or at its natural value", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/scale", label: "scale", kind: "real", optional: false, meaning: "How many times its natural size the tree is drawn: every position and length of the grown wood, after the engine grew it at its natural size, so its topology is the natural tree's. Leaves and flowers keep their own size; the leaves keep their spacing along the wood. One is the natural tree.", unit: "times the natural size", low: 0.1, high: 100, lowOpen: false, zero: false, applies: "`enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/backReflectance", label: "back reflectance", kind: "real", optional: false, meaning: "What a leaf's underside mirrors at normal incidence, as a metal does: the sun's glint and the sky's sheen off the back of the blade, tinted by the back tint, taken from the face's diffuse. Zero mirrors nothing and leaves the back as the natural leaf's.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/backRed", label: "back red", kind: "real", optional: false, meaning: "The colour the underside mirrors in, a linear reflectance per channel: a metal's reflection is its colour. Silver is near white.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`enabled` off, or `backReflectance` zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/backGreen", label: "back green", kind: "real", optional: false, meaning: "The green channel of `back_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`enabled` off, or `backReflectance` zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/backBlue", label: "back blue", kind: "real", optional: false, meaning: "The blue channel of `back_red`.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`enabled` off, or `backReflectance` zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/marginReflectance", label: "margin reflectance", kind: "real", optional: false, meaning: "What a leaf's margin band mirrors at normal incidence, on either face, tinted by the margin's colour: a metallic rim, taken from the band's diffuse. Zero mirrors nothing.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`enabled` off, or `/material/marginWidth` zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/roughness", label: "roughness", kind: "real", optional: false, meaning: "How rough the back and the margin are as mirrors: low is a sharp glint, high a broad sheen.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`enabled` off, or both reflectances zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/red", label: "red", kind: "real", optional: false, meaning: "Red emission.", unit: "linear", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/green", label: "green", kind: "real", optional: false, meaning: "Green emission.", unit: "linear", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/blue", label: "blue", kind: "real", optional: false, meaning: "Blue emission.", unit: "linear", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/strength", label: "strength", kind: "real", optional: false, meaning: "Peak floret radiance.", unit: "radiance", low: 0, high: 32, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/reach", label: "reach", kind: "real", optional: false, meaning: "Irradiance at the centre of the bloom.", unit: "gain", low: 0, high: 8, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/haze", label: "haze", kind: "real", optional: false, meaning: "Airlight along a full diameter.", unit: "gain", low: 0, high: 2, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/period", label: "period", kind: "real", optional: false, meaning: "Seconds per cycle, zero for steady light.", unit: "seconds", low: 0, high: 86400, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, period or depth zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/phase", label: "phase", kind: "real", optional: false, meaning: "Cycle offset.", unit: "turns", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, period or depth zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/depth", label: "depth", kind: "real", optional: false, meaning: "Fraction lost at minimum.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, period or depth zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/shape", label: "shape", kind: "real", optional: false, meaning: "Sharpness of the raised cosine.", unit: "exponent increment", low: 0, high: 4, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, period or depth zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/drops", label: "drops", kind: "real", optional: false, meaning: "Falling drops per floret.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, drops, speed or size zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/fallSpeed", label: "fall speed", kind: "real", optional: false, meaning: "Speed toward the ground.", unit: "m/s", low: 0, high: 20, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, drops, speed or size zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/dropSize", label: "drop size", kind: "real", optional: false, meaning: "Radius of a drop.", unit: "metres", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero, drops, speed or size zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/lustre", label: "lustre", kind: "real", optional: false, meaning: "Fraction of flower light caught by mirror backs and margins.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no emission or no reflective leaf surfaces", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/light/throat", label: "throat", kind: "real", optional: false, meaning: "Concentrate flower emission in the throat, shading the petal tips.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "group off, no flowers or emission zero", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/leafFrontRed", label: "leaf front red", kind: "real", optional: true, meaning: "`/material/leafFrontRed` while the group is on; unset, the natural row.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/leafFrontGreen", label: "leaf front green", kind: "real", optional: true, meaning: "`/material/leafFrontGreen` while the group is on; unset, the natural row.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/leafFrontBlue", label: "leaf front blue", kind: "real", optional: true, meaning: "`/material/leafFrontBlue` while the group is on; unset, the natural row.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/leafBackRed", label: "leaf back red", kind: "real", optional: true, meaning: "`/material/leafBackRed` while the group is on; unset, the natural row.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/leafBackGreen", label: "leaf back green", kind: "real", optional: true, meaning: "`/material/leafBackGreen` while the group is on; unset, the natural row.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/leafBackBlue", label: "leaf back blue", kind: "real", optional: true, meaning: "`/material/leafBackBlue` while the group is on; unset, the natural row.", unit: "reflectance", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/marginRed", label: "margin red", kind: "real", optional: true, meaning: "`/material/marginRed` while the group is on; unset, the natural row.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/marginGreen", label: "margin green", kind: "real", optional: true, meaning: "`/material/marginGreen` while the group is on; unset, the natural row.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/material/marginBlue", label: "margin blue", kind: "real", optional: true, meaning: "`/material/marginBlue` while the group is on; unset, the natural row.", unit: "offset", low: -1, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural", drawn: true },
  { path: "/supernatural/bloom/florets", label: "florets", kind: "real", optional: true, meaning: "`/bloom/florets` while the group is on; unset, the natural row.", unit: "florets", low: 1, high: Infinity, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/rachis", label: "rachis", kind: "real", optional: true, meaning: "`/bloom/rachis` while the group is on; unset, the natural row.", unit: "m", low: 0, high: 5, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/droop", label: "droop", kind: "real", optional: true, meaning: "`/bloom/droop` while the group is on; unset, the natural row.", unit: "share", low: -1, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/pedicel", label: "pedicel", kind: "real", optional: true, meaning: "`/bloom/pedicel` while the group is on; unset, the natural row.", unit: "m", low: 0, high: 2, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/spread", label: "spread", kind: "real", optional: true, meaning: "`/bloom/spread` while the group is on; unset, the natural row.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/taper", label: "taper", kind: "real", optional: true, meaning: "`/bloom/taper` while the group is on; unset, the natural row.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/petals", label: "petals", kind: "real", optional: true, meaning: "`/bloom/petals` while the group is on; unset, the natural row.", unit: "petals", low: 1, high: 12, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/open", label: "open", kind: "real", optional: true, meaning: "`/bloom/open` while the group is on; unset, the natural row.", unit: "degrees", low: 0, high: 180, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/petalLength", label: "petal length", kind: "real", optional: true, meaning: "`/bloom/petalLength` while the group is on; unset, the natural row.", unit: "m", low: 0.0001, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/petalWidth", label: "petal width", kind: "real", optional: true, meaning: "`/bloom/petalWidth` while the group is on; unset, the natural row.", unit: "m", low: 0.0001, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/petalWidest", label: "petal widest", kind: "real", optional: true, meaning: "`/bloom/petalWidest` while the group is on; unset, the natural row.", unit: "share of the petal", low: 0.05, high: 0.95, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/petalCup", label: "petal cup", kind: "real", optional: true, meaning: "`/bloom/petalCup` while the group is on; unset, the natural row.", unit: "share of the half-width", low: -2, high: 2, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/petalCurl", label: "petal curl", kind: "real", optional: true, meaning: "`/bloom/petalCurl` while the group is on; unset, the natural row.", unit: "share of the length", low: -2, high: 2, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/stamens", label: "stamens", kind: "real", optional: true, meaning: "`/bloom/stamens` while the group is on; unset, the natural row.", unit: "stamens", low: 0, high: 64, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/stamenLength", label: "stamen length", kind: "real", optional: true, meaning: "`/bloom/stamenLength` while the group is on; unset, the natural row.", unit: "m", low: 0.0001, high: 0.1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/stamenWidth", label: "stamen width", kind: "real", optional: true, meaning: "`/bloom/stamenWidth` while the group is on; unset, the natural row.", unit: "m", low: 0.00001, high: 0.05, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/scatter", label: "scatter", kind: "real", optional: true, meaning: "`/bloom/scatter` while the group is on; unset, the natural row.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/opens", label: "opens", kind: "real", optional: true, meaning: "`/bloom/opens` while the group is on; unset, the natural row.", unit: "share of the year", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/lasts", label: "lasts", kind: "real", optional: true, meaning: "`/bloom/lasts` while the group is on; unset, the natural row.", unit: "share of the year", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/bloom/stagger", label: "stagger", kind: "real", optional: true, meaning: "`/bloom/stagger` while the group is on; unset, the natural row.", unit: "share of the window", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/canopy/size", label: "size", kind: "real", optional: true, meaning: "`/canopy/size` while the group is on; unset, the natural row.", unit: "multiple of the element", low: 0, high: 1000, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age0", label: "age0", kind: "real", optional: true, meaning: "`/space/ages/0/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age1", label: "age1", kind: "real", optional: true, meaning: "`/space/ages/1/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age2", label: "age2", kind: "real", optional: true, meaning: "`/space/ages/2/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age3", label: "age3", kind: "real", optional: true, meaning: "`/space/ages/3/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age4", label: "age4", kind: "real", optional: true, meaning: "`/space/ages/4/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age5", label: "age5", kind: "real", optional: true, meaning: "`/space/ages/5/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age6", label: "age6", kind: "real", optional: true, meaning: "`/space/ages/6/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age7", label: "age7", kind: "real", optional: true, meaning: "`/space/ages/7/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age8", label: "age8", kind: "real", optional: true, meaning: "`/space/ages/8/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age9", label: "age9", kind: "real", optional: true, meaning: "`/space/ages/9/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age10", label: "age10", kind: "real", optional: true, meaning: "`/space/ages/10/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age11", label: "age11", kind: "real", optional: true, meaning: "`/space/ages/11/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age12", label: "age12", kind: "real", optional: true, meaning: "`/space/ages/12/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age13", label: "age13", kind: "real", optional: true, meaning: "`/space/ages/13/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/flowering/age14", label: "age14", kind: "real", optional: true, meaning: "`/space/ages/14/flowering` while the group is on; unset, the natural share.", unit: "share of the age's nodes", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age0", label: "age0", kind: "real", optional: true, meaning: "`/space/ages/0/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age1", label: "age1", kind: "real", optional: true, meaning: "`/space/ages/1/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age2", label: "age2", kind: "real", optional: true, meaning: "`/space/ages/2/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age3", label: "age3", kind: "real", optional: true, meaning: "`/space/ages/3/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age4", label: "age4", kind: "real", optional: true, meaning: "`/space/ages/4/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age5", label: "age5", kind: "real", optional: true, meaning: "`/space/ages/5/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age6", label: "age6", kind: "real", optional: true, meaning: "`/space/ages/6/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age7", label: "age7", kind: "real", optional: true, meaning: "`/space/ages/7/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age8", label: "age8", kind: "real", optional: true, meaning: "`/space/ages/8/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age9", label: "age9", kind: "real", optional: true, meaning: "`/space/ages/9/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age10", label: "age10", kind: "real", optional: true, meaning: "`/space/ages/10/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age11", label: "age11", kind: "real", optional: true, meaning: "`/space/ages/11/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age12", label: "age12", kind: "real", optional: true, meaning: "`/space/ages/12/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age13", label: "age13", kind: "real", optional: true, meaning: "`/space/ages/13/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/internode/age14", label: "age14", kind: "real", optional: true, meaning: "`/space/ages/14/internode` while the group is on; unset, the natural internode length.", unit: "m", low: 0.000001, high: 100, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age0", label: "age0", kind: "real", optional: true, meaning: "`/space/ages/0/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age1", label: "age1", kind: "real", optional: true, meaning: "`/space/ages/1/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age2", label: "age2", kind: "real", optional: true, meaning: "`/space/ages/2/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age3", label: "age3", kind: "real", optional: true, meaning: "`/space/ages/3/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age4", label: "age4", kind: "real", optional: true, meaning: "`/space/ages/4/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age5", label: "age5", kind: "real", optional: true, meaning: "`/space/ages/5/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age6", label: "age6", kind: "real", optional: true, meaning: "`/space/ages/6/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age7", label: "age7", kind: "real", optional: true, meaning: "`/space/ages/7/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age8", label: "age8", kind: "real", optional: true, meaning: "`/space/ages/8/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age9", label: "age9", kind: "real", optional: true, meaning: "`/space/ages/9/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age10", label: "age10", kind: "real", optional: true, meaning: "`/space/ages/10/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age11", label: "age11", kind: "real", optional: true, meaning: "`/space/ages/11/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age12", label: "age12", kind: "real", optional: true, meaning: "`/space/ages/12/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age13", label: "age13", kind: "real", optional: true, meaning: "`/space/ages/13/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/supernatural/primary/age14", label: "age14", kind: "real", optional: true, meaning: "`/space/ages/14/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.", unit: "m", low: 0, high: 1, lowOpen: false, zero: false, applies: "`/supernatural/enabled` off", reach: "mature", group: "supernatural" },
  { path: "/traits/wood/rhoDry", label: "rho dry", kind: "real", optional: false, meaning: "Oven-dry wood density.", unit: "kg/m3", low: 50, high: 1500, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/rhoGreen", label: "rho green", kind: "real", optional: false, meaning: "Green living wood density used for gravity sag.", unit: "kg/m3", low: 100, high: 2000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/moeGpa", label: "moe gpa", kind: "real", optional: false, meaning: "Green wood modulus of elasticity.", unit: "GPa", low: 0.5, high: 40, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/workingStressMpa", label: "working stress mpa", kind: "real", optional: false, meaning: "Working bending stress limit driving mechanical girth reinforcement.", unit: "MPa", low: 1, high: 100, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/carbonFraction", label: "carbon fraction", kind: "real", optional: false, meaning: "Dry-mass carbon fraction of wood.", unit: "-", low: 0.2, high: 0.7, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/growthResp", label: "growth resp", kind: "real", optional: false, meaning: "Construction respiration overhead fraction per unit tissue carbon.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/sapwoodResp", label: "sapwood resp", kind: "real", optional: false, meaning: "Annual sapwood maintenance respiration rate.", unit: "1/yr", low: 0, high: 0.2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/nscCapFrac", label: "nsc cap frac", kind: "real", optional: false, meaning: "Non-structural carbon reserve capacity as a share of sapwood carbon.", unit: "-", low: 0.01, high: 0.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/leafPerSapwoodLo", label: "leaf per sapwood lo", kind: "real", optional: false, meaning: "Leaf-to-sapwood ratio at the lower height anchor.", unit: "m2/cm2", low: 0.05, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/leafPerSapwoodHi", label: "leaf per sapwood hi", kind: "real", optional: false, meaning: "Leaf-to-sapwood ratio at the upper height anchor.", unit: "m2/cm2", low: 0.05, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/rLsHLo", label: "r ls h lo", kind: "real", optional: false, meaning: "Lower height anchor for leaf-to-sapwood interpolation.", unit: "m", low: 0, high: 100, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/rLsHHi", label: "r ls h hi", kind: "real", optional: false, meaning: "Upper height anchor for leaf-to-sapwood interpolation.", unit: "m", low: 1, high: 200, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/sapwoodRingsLo", label: "sapwood rings lo", kind: "real", optional: false, meaning: "Conducting sapwood ring lifespan at the young age anchor.", unit: "yr", low: 1, high: 500, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/sapwoodRingsHi", label: "sapwood rings hi", kind: "real", optional: false, meaning: "Conducting sapwood ring lifespan at the old age anchor.", unit: "yr", low: 1, high: 500, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/nSapYLo", label: "n sap y lo", kind: "real", optional: false, meaning: "Young age anchor for sapwood ring lifespan interpolation.", unit: "yr", low: 0, high: 500, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/nSapYHi", label: "n sap y hi", kind: "real", optional: false, meaning: "Old age anchor for sapwood ring lifespan interpolation.", unit: "yr", low: 1, high: 1000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/lmaC", label: "lma c", kind: "real", optional: false, meaning: "Leaf carbon mass per unit leaf area.", unit: "kgC/m2", low: 0.005, high: 0.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/leafWetKgM2", label: "leaf wet kg m2", kind: "real", optional: false, meaning: "Wet leaf mass per unit leaf area used in gravity sag.", unit: "kg/m2", low: 0.01, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/leafDarkRespRate", label: "leaf dark resp rate", kind: "real", optional: false, meaning: "Annual leaf dark respiration rate per unit leaf carbon.", unit: "1/yr", low: 0, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/frootMaintRate", label: "froot maint rate", kind: "real", optional: false, meaning: "Annual fine-root maintenance respiration rate.", unit: "1/yr", low: 0, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/leafYears", label: "leaf years", kind: "real", optional: false, meaning: "Mean leaf/needle/frond lifespan in years (1 for deciduous, >1 evergreen).", unit: "yr", low: 0.5, high: 30, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/pMax", label: "p max", kind: "real", optional: false, meaning: "Maximum sunlit gross carbon assimilation per unit leaf area per year.", unit: "kgC/m2/yr", low: 0.05, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/lightHalf", label: "light half", kind: "real", optional: false, meaning: "Michaelis-Menten half-saturation light level (shade tolerance).", unit: "-", low: 0.01, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/extinctionK", label: "extinction k", kind: "real", optional: false, meaning: "Beer-Lambert canopy light extinction coefficient.", unit: "-", low: 0.05, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/fineRootRatio", label: "fine root ratio", kind: "real", optional: false, meaning: "Fine-root carbon mass per unit leaf carbon mass.", unit: "-", low: 0, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/coarseRootRatio", label: "coarse root ratio", kind: "real", optional: false, meaning: "Coarse-root carbon overhead per unit stem wood carbon. It bounds the volume of the drawn roots; at zero the tree has no wood for any root and stands without them.", unit: "-", low: 0, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/storageParenchyma", label: "storage parenchyma", kind: "real", optional: false, meaning: "Water-storing parenchyma the cambium deposits each year, as cross-section per unit of the structural wood it lays down that year; dormant at zero.", unit: "m2/m2", low: 0, high: 12, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/storageFocus", label: "storage focus", kind: "real", optional: false, meaning: "How far along the water column the parenchyma deposit reaches: 0 holds it at the collar, 1 carries it up the stem and out along the scaffolds; dormant while storageParenchyma is zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/limbMoeShare", label: "limb moe share", kind: "real", optional: false, meaning: "Stiffness of a limb's green wood along the grain, as a share of its stem's (`moeGpa`): compression wood and young rings make a conifer's limbs a third as stiff.", unit: "share", low: 0.05, high: 1.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/creepRatio", label: "creep ratio", kind: "real", optional: false, meaning: "How much further green wood gives over the years under a load than it does at once: 1 doubles the bend.", unit: "-", low: 0, high: 10, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/wood/reactionStrain", label: "reaction strain", kind: "real", optional: false, meaning: "Difference in strain between the two sides of a new ring as its reaction wood matures, which turns wood that still widens back to the pitch it was laid at, and a stem upright; dormant at zero.", unit: "microstrain", low: 0, high: 5000, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/form/heightScale", label: "height scale", kind: "real", optional: false, meaning: "Hydraulic potential height scale.", unit: "m", low: 0.25, high: 200, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/shootMaxM", label: "shoot max m", kind: "real", optional: false, meaning: "Maximum annual structural shoot elongation length.", unit: "m", low: 0.05, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/apicalControl", label: "apical control", kind: "real", optional: false, meaning: "Apical control suppressing lateral vigor relative to leaders. Over 0.55 a wall also holds side branches short; it is a rule, not a cause, and goes once the Norway spruce holds its width without it.", unit: "-", low: 0.05, high: 0.99, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/branchReadiness", label: "branch readiness", kind: "real", optional: false, meaning: "Expected lateral structural buds released per sunlit leader flush.", unit: "-", low: 0, high: 20, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/paStepBranch", label: "pa step branch", kind: "real", optional: false, meaning: "Physiological age increment on branching to a daughter order.", unit: "-", low: 0.01, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/paAgingRate", label: "pa aging rate", kind: "real", optional: false, meaning: "Annual physiological aging rate along committed flushes.", unit: "1/yr", low: 0, high: 0.2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/insertionRad", label: "insertion rad", kind: "real", optional: false, meaning: "Base lateral insertion angle off parent axis.", unit: "rad", low: 0.05, high: 2.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/insertionPaSlope", label: "insertion pa slope", kind: "real", optional: false, meaning: "Change in insertion angle across physiological age.", unit: "rad", low: -1.5, high: 1.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/lateralAngleTarget", label: "lateral angle target", kind: "real", optional: false, meaning: "Target elevation angle of young lateral shoots.", unit: "rad", low: -1.5, high: 1.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/lateralPitchHi", label: "lateral pitch hi", kind: "real", optional: false, meaning: "Target elevation angle of high-PA distal shoots.", unit: "rad", low: -1.5, high: 1.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/tropism", label: "tropism", kind: "real", optional: false, meaning: "Gravitropic steering strength on low-PA shoots.", unit: "-", low: -2, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/tropismHi", label: "tropism hi", kind: "real", optional: false, meaning: "Gravitropic steering strength on high-PA distal shoots.", unit: "-", low: -2, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/phototropism", label: "phototropism", kind: "real", optional: false, meaning: "Phototropic steering toward the light gradient and the open side of the sky.", unit: "-", low: 0, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/wanderRadPerM", label: "wander rad per m", kind: "real", optional: false, meaning: "Stochastic angular wander rate on low-PA shoots.", unit: "rad/m", low: 0, high: 4, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/wanderHi", label: "wander hi", kind: "real", optional: false, meaning: "Stochastic angular wander rate on high-PA shoots.", unit: "rad/m", low: 0, high: 4, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/sympodialAbort", label: "sympodial abort", kind: "real", optional: false, meaning: "Annual probability of terminal bud sympodial abortion.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/phyllotaxisRad", label: "phyllotaxis rad", kind: "real", optional: false, meaning: "Phyllotactic divergence angle between successive nodes.", unit: "rad", low: 0.1, high: 6.2832, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/acrotonyStart", label: "acrotony start", kind: "real", optional: false, meaning: "Fractional position along parent flush where acrotonic laterals begin.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/whorlStrength", label: "whorl strength", kind: "real", optional: false, meaning: "Radial whorl clustering on leaders (0 spiral, 1 conifer whorl).", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/lateralPlanarity", label: "lateral planarity", kind: "real", optional: false, meaning: "Horizontal flank planarity on side boughs (0 3D, 1 bilateral fan).", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/boughUpturn", label: "bough upturn", kind: "real", optional: false, meaning: "Radial bough-tip upturn angle; dormant at zero.", unit: "rad", low: -1.5, high: 1.5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/upturnHalfM", label: "upturn half m", kind: "real", optional: false, meaning: "Half-saturation radius for bough-tip upturn.", unit: "m", low: 0.1, high: 20, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigRadialScale", label: "twig radial scale", kind: "real", optional: false, meaning: "Radial scaling of draw-time twig reach with distance from trunk.", unit: "-", low: 0, high: 2, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/neighbourCloseness", label: "neighbour closeness", kind: "real", optional: false, meaning: "How closely the tree grew up among neighbours: 0 in the open, 1 in a dense wood. The closer, the more of the light from the side is gone, so low limbs die and the trunk below the crown is bare.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/neighbourHeight", label: "neighbour height", kind: "real", optional: false, meaning: "How tall the neighbours stand that `neighbourCloseness` sets round the tree, as a share of its own height, every year of its life. It describes the place and not the species: at 1 they reach the tree's own top, and a tree alone has none. The taller they are, the higher the light begins, so the higher the crown and the shorter the limbs under it.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "`neighbourCloseness` zero", reach: "mature", group: "branching" },
  { path: "/traits/form/primaryRadiusM", label: "primary radius m", kind: "real", optional: false, meaning: "Primary shoot radius (and columnar monocot stem radius when secondaryGrowth is 0).", unit: "m", low: 0.001, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/secondaryGrowth", label: "secondary growth", kind: "real", optional: false, meaning: "Cambial secondary thickening share (1 woody, 0 columnar monocot).", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/caulineFrac", label: "cauline frac", kind: "real", optional: false, meaning: "Cauline fine-shoot share along wood (1 woody, 0 apical rosette only).", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/rosetteLeafCap", label: "rosette leaf cap", kind: "real", optional: false, meaning: "Apical rosette leaf-area capacity at a living stem apex; dormant at zero.", unit: "m2", low: 0, high: 500, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/budStockPerM", label: "bud stock per m", kind: "real", optional: false, meaning: "Dormant epicormic bud stock per metre of structural stem.", unit: "1/m", low: 0, high: 200, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/budDecayRate", label: "bud decay rate", kind: "real", optional: false, meaning: "Annual exponential decay rate of dormant epicormic buds.", unit: "1/yr", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/fineShootLenM", label: "fine shoot len m", kind: "real", optional: false, meaning: "Representative fine-shoot twig length.", unit: "m", low: 0.01, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/fineShootLeafM2", label: "fine shoot leaf m2", kind: "real", optional: false, meaning: "What the leaves of one fine shoot cover: their area, one side, without what lies behind other leaves of the shoot. The crown is counted, shaded, fed and paid by it, and as many leaves are drawn as cover it. Of a palm it is one frond's whole leaf.", unit: "m2", low: 0.001, high: 10, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigDroopLo", label: "twig droop lo", kind: "real", optional: false, meaning: "How far the shoots of vigorous axes hang under their own weight: raising it bends them down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy` works against it. Halved at 40% of primary diameter; read at low physiological age.", unit: "-", low: -2, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigDroopHi", label: "twig droop hi", kind: "real", optional: false, meaning: "How far the shoots of old, slow axes hang under their own weight: raising it bends them down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy` works against it. Halved at 40% of primary diameter; read at high physiological age.", unit: "-", low: -2, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigReachM", label: "twig reach m", kind: "real", optional: false, meaning: "Legacy terminal reach multiplier relative to 0.85 m, applied to shoot vigour and leaf persistence.", unit: "m", low: 0.05, high: 5, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigPlagiotropy", label: "twig plagiotropy", kind: "real", optional: false, meaning: "Legacy bias around lateral planarity, neutral at 0.42.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigLightSeek", label: "twig light seek", kind: "real", optional: false, meaning: "Legacy multiplier on terminal phototropism, neutral at 0.55.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigForkProb", label: "twig fork prob", kind: "real", optional: false, meaning: "Legacy multiplier on terminal bud release, neutral at 0.82 and zero to suppress forks.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/apicalRelax", label: "apical relax", kind: "real", optional: false, meaning: "Share of apical control a tree gives up toward lateral parity as its height nears apicalRelaxHeightM (or heightScale when zero); dormant at zero.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/apicalRelaxHeightM", label: "apical relax height m", kind: "real", optional: false, meaning: "Tree height at which apical relaxation completes; at zero, eases over heightScale.", unit: "m", low: 0, high: 200, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/sympodialOrderDecay", label: "sympodial order decay", kind: "real", optional: false, meaning: "Per-order attenuation of sympodial relay splitting above the trunk; dormant at zero.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/oppositeBranching", label: "opposite branching", kind: "real", optional: false, meaning: "Opposite-decussate lateral branch pairing share (0 alternate/spiral, 1 paired 180-degree laterals with 90-degree decussate twist); dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/basitony", label: "basitony", kind: "real", optional: false, meaning: "Proximal collar bud release and reiterative basal multi-stem propensity (0 single-stem acrotonic trunk, 1 strong basal/coppice reiteration); dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/crownArrest", label: "crown arrest", kind: "real", optional: false, meaning: "Determinate flat-topped, umbrella, tabular, and candelabra crown arrest at release height (`apicalRelaxHeightM`, or `heightScale` when zero): arrests vertical central-leader elongation, releases stout radiating summit boughs, and flattens upper shoots into a horizontal umbrella canopy; dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/basalStoolSpread", label: "basal stool spread", kind: "real", optional: false, meaning: "Share of basal renewal supported by the root crown. Raise with basitony to spread independently rooted canes across the soil.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/basalBudRelease", label: "basal bud release", kind: "real", optional: false, meaning: "Early lateral bud release on the seedling and basal canes. Shortens the first flush as more buds share its vigour. Dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/basalDecumbency", label: "basal decumbency", kind: "real", optional: false, meaning: "Outward growth at emergence of the seedling and basal canes before gravitropic recovery. Dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/shootOrthotropy", label: "shoot orthotropy", kind: "real", optional: false, meaning: "Tendency for upper lateral buds and extending shoots to turn toward the sky.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/twigSlenderness", label: "twig slenderness", kind: "real", optional: false, meaning: "How little wood a hanging shoot lays down for its length: the length over the diameter of one that hangs with all its weight. A shoot that holds itself up keeps 36, and one between takes its share. None is under 2 mm thick at its base, the girth of a living tip.", unit: "length/diameter", low: 36, high: Infinity, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/shootHardening", label: "shoot hardening", kind: "real", optional: false, meaning: "How readily a young shoot's tip dies back into a thorn: its bud gives up, the shoot stops short, and its last `thornLength` turns to bare wood that ends in a point. A short shoot, which had little growth left, hardens first and a long one last; at 1 every shoot ends so, and a limb runs out in a thorn too until its bud grows on. A twig's thorn stays for as long as the twig does. Dormant at zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/thornLength", label: "thorn length", kind: "real", optional: false, meaning: "The length of a grown thorn, from its foot to its point. Read where `shootHardening` is above zero.", unit: "m", low: 0.0001, high: Infinity, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/prickleDensity", label: "prickle density", kind: "real", optional: false, meaning: "How many prickles young bark bears, each a cone of cork that stands on the bark alone, as on a kapok's trunk. A trunk's bark widens as it thickens, and only the bark a year adds brings prickles of its own, so those that stand there move apart: a slow old trunk ends up nearly bare. Dormant at zero.", unit: "/m²", low: 0, high: Infinity, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/prickleLength", label: "prickle length", kind: "real", optional: false, meaning: "How far a prickle that grows fast stands out of the bark at the age of `prickleLife`. Each adds cork every year at a pace of its own, so the young stand small among the old. On wood thinner than its foot it is as narrow as the wood; one more than three limb radii long stays shorter. Read where `prickleDensity` is above zero.", unit: "m", low: 0.0001, high: Infinity, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/prickleHook", label: "prickle hook", kind: "real", optional: false, meaning: "How far a prickle's point bends back toward the foot of its limb: at 0 it stands straight out, at 1 it is a rose's hook. Read where `prickleDensity` is above zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/prickleLife", label: "prickle life", kind: "real", optional: false, meaning: "How long a prickle lasts in the mean before the bark sheds it, wearing down over its last years. Each has its own span, from half of this to one and a half times it. Read where `prickleDensity` is above zero.", unit: "yr", low: 0, high: Infinity, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/prickleEarly", label: "prickle early", kind: "real", optional: false, meaning: "How much of a prickle is a young shoot's own skin, which comes with the shoot and is full grown in its first season, as on a rose's cane; the rest is cork that each year adds, as on a kapok's trunk. At 1 the leafy shoots bear as many as `prickleDensity` says and later rings bring none, so those of a cane stay as they came; at 0 only limbs bear them. Read where `prickleDensity` is above zero.", unit: "share", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/form/deadWoodYearsPerCm", label: "dead wood years per cm", kind: "real", optional: false, meaning: "How long a dead limb stands before it falls, by its thickness: a piece 3 cm thick stands three times this many years, and falls with what bore it. A limb wears back from its thin ends, and a stub is the last to go. At zero a limb is gone the year it dies. That the time goes with the thickness is our reasoning and not taken from a source.", unit: "yr/cm", low: 0, high: Infinity, lowOpen: false, zero: false, applies: "", reach: "mature", group: "branching" },
  { path: "/traits/roots/plate", label: "plate", kind: "real", optional: false, meaning: "Share of stem bending capacity the species strives to carry on surface lateral roots; dormant at zero. A tree whose `coarseRootRatio` cannot pay for it gets the share its wood affords, and its measures say how much is missing.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/roots/count", label: "count", kind: "real", optional: false, meaning: "Real-valued count of major surface lateral roots leaving the collar.", unit: "-", low: 0, high: 16, lowOpen: false, zero: false, applies: "`plate` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/buttress", label: "buttress", kind: "real", optional: false, meaning: "Section height-over-width ratio at the trunk collar minus one (0 round, >0 fluted buttress).", unit: "-", low: 0, high: 30, lowOpen: false, zero: false, applies: "`plate` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/exposure", label: "exposure", kind: "real", optional: false, meaning: "Surface root exposure along the lateral outside the collar (0 buried past collar, 1 high riding); collar buttress stays anchored 0.6a below ground per the emitter rule.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`plate` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/reach", label: "reach", kind: "real", optional: false, meaning: "Nominal lateral length from the collar in radii of the collar's structural wood, which is the whole collar where it holds no storage parenchyma. Each root enters the soil before its tip.", unit: "collar radii", low: 0, high: 40, lowOpen: false, zero: false, applies: "`plate` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/sinuosity", label: "sinuosity", kind: "real", optional: false, meaning: "Horizontal heading wander amplitude and gentle vertical undulation along surface roots.", unit: "rad", low: 0, high: 1.5, lowOpen: false, zero: false, applies: "`plate` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/forking", label: "forking", kind: "real", optional: false, meaning: "Expected area-conserving fork sites per 1.2 metres of surface root run.", unit: "1/1.2m", low: 0, high: 3, lowOpen: false, zero: false, applies: "`plate` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/adventitiousRooting", label: "adventitious rooting", kind: "real", optional: false, meaning: "Propensity of mature stem and limb tissue to initiate roots above ground, dormant at zero.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "", reach: "mature", group: "form" },
  { path: "/traits/roots/aerialPersistence", label: "aerial persistence", kind: "real", optional: false, meaning: "Tolerance of drying that sustains root initiation farther from soil and on higher orders.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`adventitiousRooting` above zero", reach: "mature", group: "form" },
  { path: "/traits/roots/rootGravitropism", label: "root gravitropism", kind: "real", optional: false, meaning: "Strength of downward turning as an emerging root grows away from its bearer.", unit: "-", low: 0, high: 1, lowOpen: false, zero: false, applies: "`adventitiousRooting` above zero", reach: "mature", group: "form" },
];
export const PARAMETERS_REVISION = "07a06df4080b7c55";
export const CORE_VERSION = "0.1.0";
