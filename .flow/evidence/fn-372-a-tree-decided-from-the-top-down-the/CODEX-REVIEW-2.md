1. **E4 is a conditional accounting identity, and its stated consequences do not follow.**  
   **Where:** DESIGN-2 §2, E4; DESIGN §8a.8.

   With annual ring area \(a_y\), cumulative wood \(A_y\), fixed integer lifetime \(N\), and every surviving ring still functioning as sapwood,
   \[
   S_y=\sum_{j=y-N+1}^{y}a_j=A_y-A_{y-N}.
   \]
   Thus \(A_y=S_y+A_{y-N}\) is correct **under those assumptions**, with a specified pre-birth boundary. Subtracting consecutive years gives
   \[
   a_y=S_y-S_{y-1}+a_{y-N}.
   \]

   Three failures follow.

   - **Constant sapwood does not imply constant annual rings.** Once \(S\) is constant, \(a_y=a_{y-N}\). Rings repeat an \(N\)-year pattern; their mean is \(S/N\). For example, constant \(S\) from birth and zero pre-birth wood produces a ring of area \(S\) every \(N\) years and zero between. E4 does not derive White’s constant annual ring area.
   - **Falling leaf can require negative wood growth.** With \(N=16\), \(S_1=100\), \(S_2=50\), and zero prehistory, E4 gives \(A_1=100\), \(A_2=50\), hence \(a_2=-50\). Existing wood cannot disappear because its leaf disappears. Disused conducting tissue and heartwood are different stocks, as SURVEY §3c explicitly records.
   - **Changing \(N\) breaks the printed expansion.** For \(N=N(y)\), recursive substitution visits
     \[
     t_0=y,\qquad t_{j+1}=t_j-N(t_j),
     \]
     not \(y,y-N(y),y-2N(y),\ldots\). A current-age window also retroactively changes which old rings count as sapwood. At oak age 100, increasing \(N\) from 16 to 20.4 moves the cutoff backwards from 83 at age 99 to 79.6, potentially reactivating already retired wood.

   As a numerical counterexample, using the specified crown, \(\lambda=3.5\), constant allowable \(\sigma=4.35\), and the changing-\(N\) recurrence continuously extended to fractional ages gives \(A_{99}=10{,}858\) and \(A_{100}=10{,}246\ \mathrm{cm^2}\). The “new ring” is **−611 cm²**. At the transition after 200 it is **−1.61×10³ cm²**. A tree with entirely positive traits loses trunk area.

2. **The limb leaf rule does not define an exact partition, so neither limb leaf nor trunk sapwood is uniquely determined.**  
   **Where:** DESIGN-2 §2, “Leaf”; DESIGN §8a.7.

   Full annuli telescope only for one ordered sequence:
   \[
   \sum_{i=1}^{m}\lambda\pi(r_i^2-r_{i+1}^2)
   =\lambda\pi r_1^2,
   \qquad r_{m+1}=0.
   \]
   This requires nested footprints, every boundary used exactly twice with opposite signs, and a terminal disk assigned to the highest limb.

   Actual directional limbs require an angular partition. In a sector of width \(\Delta\theta\), an annulus has area
   \[
   \tfrac12\Delta\theta(r_i^2-r_{i+1}^2).
   \]
   “In its direction” must therefore identify **every overlapping angular sector**, the upper coverage in each sector, and the limb owning each remaining patch. An azimuth alone has zero area. Nearest azimuth is insufficient: sectors may overlap, leave gaps, or change ownership with height. Multiple whorl limbs cannot each own a full annulus.

   Furthermore, directional coverage generally totals
   \[
   \tfrac12\int_0^{2\pi}R(\theta)^2\,d\theta,
   \]
   which equals \(\pi R_{\text{oldest}}^2\) only under an additional circular-envelope assumption.

   A limb’s **reach** is independently evaluable. Its **leaf** requires other limbs’ existence, ages, angular footprints and ordering. Knowing the next limb’s age after identifying it does not make that identification local. Its section also requires those allocations at historical ages. The claimed independent limb computation has not been established.

3. **E2 makes the proposed death event impossible at finite age for ordinary positive traits.**  
   **Where:** DESIGN-2 §2, E2 and “Death”.

   Put \(k=r_0/R_{\max}>0\). For a lower limb aged \(\tau\) and an upper limb younger by \(\delta>0\),
   \[
   r(\tau)-r(\tau-\delta)
   =R_{\max}e^{-k\tau}(e^{k\delta}-1)>0.
   \]
   The upper limb never catches the lower one. Their annular difference remains positive at every finite age, including every year through 300.

   Therefore, under the stated common traits:

   - Distinct-age limbs never die by this rule.
   - The lowest surviving limb remains the lowest; the crown base does not rise through shedding.
   - Same-age limbs have equal reach immediately. If they compete for the same region, the rule needs a tie policy or assigns zero leaf from birth.
   - Floating-point equality or a “near enough” threshold could trigger deaths, but would introduce an unstated numerical mortality rule.

   For any fixed pair, the annular leaf tends to zero asymptotically. That does **not** mean all limbs die at a finite time. It also creates declining limb sapwood demand, exposing E4’s negative-ring problem even while whole-tree leaf increases.

4. **Section 4’s trunk numbers cannot be reproduced uniquely; defensible bounds already contradict the young-tree values.**  
   **Where:** DESIGN-2 §4; DESIGN §3 and §8a.7–8.

   Taking the table’s implicit convention that the oldest limb has age \(t\),
   \[
   H(t)=34.8(1-e^{-0.4t/34.8}),\quad
   R(t)=14(1-e^{-0.134t/14}),\quad
   L(t)=\lambda\pi R(t)^2.
   \]

   Recalculation to three significant figures gives:

   | Age | Height, m | Radius, m | Leaf at \(\lambda=3.5\), m² | Leaf at \(\lambda=1.8\), m² |
   |---:|---:|---:|---:|---:|
   | 40 | 12.8 | 4.45 | 218 | 112 |
   | 80 | 20.9 | 7.49 | 617 | 317 |
   | 300 | 33.7 | 13.2 | \(1.92\times10^3\) | 986 |

   The crown figures are within 5%.

   The prescribed oak coefficient is
   \[
   \sigma(h)=4.35\left[1-0.38\,
   \operatorname{clamp}\left(\frac{h-10}{15},0,1\right)\right].
   \]
   The trunk must use the **leaf-weighted mean over limb-base heights**. It cannot simply use \(\sigma(H(t))\), nor assign every limb the mature value \(2.697\).

   Since every base height lies between zero and \(H(t)\), any valid nonnegative leaf allocation satisfies
   \[
   \sigma(H(t))L(t)\le S(t)\le4.35L(t).
   \]
   These bounds can be propagated through E4 without inventing limb shares.

   At 40, the sampled ages are \(40,24,8\), giving
   \[
   1326.48\le A_{40}\le1394.39\ \mathrm{cm^2}.
   \]
   At 80 they are \(80,64,48,32,16\), giving
   \[
   5451.27\le A_{80}\le6763.74\ \mathrm{cm^2}.
   \]
   With \(D=\sqrt{4A/\pi}\):

   | Age | \(\lambda\) | Claimed diameter, cm | Permissible diameter bounds, cm | Minimum discrepancy |
   |---:|---:|---:|---:|---:|
   | 40 | 3.5 | 39 | **41.1–42.1** | **+5.38%** |
   | 80 | 3.5 | 76 | **83.3–92.8** | **+9.62%** |
   | 40 | 1.8 | 28 | **29.5–30.2** | **+5.26%** |
   | 80 | 1.8 | 55 | **59.7–66.6** | **+8.63%** |

   At 300, the document gives two inequivalent calculations. Using the changing-\(N\) recurrence, with the additional continuous-age convention needed for fractional ring counts, visits
   \[
   300,\ 274.1,\ 248.2,\ 222.3,\ 196.4,\ 176,\ldots,30.4,14.4.
   \]
   It gives:

   | \(\lambda\) | Claimed diameter, cm | Conditional bounds, cm | Minimum discrepancy |
   |---:|---:|---:|---:|
   | 3.5 | 220 | **237–296** | **+7.70%** |
   | 1.8 | 157 | **170–212** | **+8.23%** |

   Freezing \(N=25.9\) across the entire historical sum instead gives **221–277 cm** and **158–199 cm**. Those are different answers to a different historical assumption. The claimed old diameters cannot be called checked outputs.

   **The annual ring at 300 is likewise undetermined.** Even the document’s approximation \(S/N\) spans **200–322 cm²** at \(\lambda=3.5\), or **103–166 cm²** at 1.8. Its quoted 200 and 103 effectively use the smallest coefficient for all leaf. They are not annual increments derived from E4. For example, the constant-\(\sigma=4.35\) changing-\(N\) calculation gives actual differences \(A_{300}-A_{299}\) of **440 cm²** and **226 cm²**, respectively. Exact values require the missing allocation and retirement conventions.

   **Nowak’s evaluation does reproduce.** Using SURVEY §3b,
   \[
   C=\frac{\pi14(12+14)}2=571.770,
   \]
   \[
   \ln Y=-4.3309+0.2942(12)+0.7312(14)
       +5.7217(0.81)-0.0148(571.770)=5.60868.
   \]
   Thus \(Y=\mathbf{273\ m^2}\) and
   \[
   \lambda=\frac{272.785}{\pi7^2}=\mathbf{1.77}.
   \]
   Neither differs from 270 and 1.8 by more than 5%.

5. **The design is not defined for every requested year, limb or parameter set.**  
   **Where:** DESIGN-2 §§2–3 and its replacement of DESIGN §8a.

   The replacement removes the previous initialization instructions without specifying:

   - Whether a newly born limb has \(\tau=0\) or 1 at its first annual observation.
   - The crown radius before the first lateral exists.
   - The leaf bearer above the highest lateral.
   - The inner boundary for a limb with no successor.
   - Integer birth counts from fractional branches-per-shoot values.
   - Same-height and same-age ordering.
   - Pre-birth values of \(A\), including negative arguments.
   - Evaluation of \(A(y-20.4)\) or \(A(y-25.9)\) in a yearly model.
   - Whether limb \(N\) follows tree age or limb age.

   These omissions affect the oak example, not just pathological fantasy inputs. The branch-count value and fork schedule are not pinned by saying “per yearly shoot”.

   The parameter domain is also unspecified. \(H_{\max}=0\), \(R_{\max}=0\) or \(N=0\) causes undefined formulas or nonterminating recursion. Zero branching is a legitimate architectural case but leaves the crown undefined. Zero outward extension makes every reach zero. No handling is supplied.

6. **E2’s universal own-age law lacks support, and contrary evidence concerns precisely the variables it removes.**  
   **Where:** DESIGN-2 §§2, 3 and 7; SURVEY §§3e–3f; SOURCE-CHECK §8a.

   E2 gives every limb the same initial extension and eventual reach, regardless of its position, axis category, parent’s developmental stage, illumination or mechanical history. It also equates an old tree’s crown radius with the asymptote of every individual limb.

   Contrary evidence includes:

   - **Niinemets and Lukjanova (2003)** measured branch-light effects in *Picea abies*, *Pinus sylvestris* and *Abies balsamea*. Higher irradiance was associated with longer shoots and more branching; shaded branches had lower extension growth. Own chronological age does not determine extension independently of the surrounding crown. [Primary paper](https://nph.onlinelibrary.wiley.com/doi/10.1046/j.1469-8137.2003.00712.x).
   - **Barthélémy and Caraglio (2007)**, summarized in SURVEY §3f, distinguish determinate and indeterminate axes, immediate and delayed branching, axis differentiation and reiteration. A single own-age saturation curve does not express these distinctions.
   - **McMahon (1973)**, checked in SOURCE-CHECK §8a, describes branches whose horizontal tip reach decreases as further length causes drooping. E2 forces horizontal reach to increase strictly.
   - **Colin and Houllier**, in SURVEY §3e, condition branch characteristics on shoot length and crown position. Their evidence does not establish an age-only branch law.

   These observations do not prove that no individual limb can approximately follow an exponential. They contradict its use as a universal, independent law.

7. **“Every trait can be looked up” confuses measurable quantities with universal, independently available species constants.**  
   **Where:** DESIGN-2 §§2–5; DESIGN §3.

   Potential height and crown radius depend on site and history. A reported maximum is not a fitted asymptote. A young limb’s observed extension is not automatically E2’s derivative at age zero. One crown observation at age 80 supplies one equation for two unknowns:
   \[
   r_0=-\frac{R_{\max}}{80}
        \ln\left(1-\frac{7.5}{R_{\max}}\right).
   \]
   Every \(R_{\max}>7.5\) gives a different matching rate. Selecting 14 and 0.134 to hit that target is calibration, even though its provisional status is disclosed.

   Leaf per projection is measurable, but the sources do not establish one invariant value across ages. Karlik’s trees were blue oaks in an overlapping grove; Widlowski’s spruce quantity combines fitted stand-tree leaf with crown geometry. Nowak sampled no oak, covered deciduous trees, and stopped at crown diameter 14 m. The proposed 300-year crown is **26.4 m wide**. The numerical match at 14 m cannot establish \(\lambda=1.8\) for that old crown.

   Sapwood per leaf varies with size and environment. SOURCE-CHECK also records a measured spruce height dependence omitted by the trait table. Oak \(N\) values are population means for German oak age classes, with substantial variation, transferred to *Q. garryana*. They are not measurements of deterministic ring lifetimes.

   Finally, annual sapwood rings and lateral-branch crowns are not traits available in this form for every tree architecture. Unbranched terminal crowns, nonannual growth rings and stems without ordinary secondary wood invalidate the stated universal scope.

8. **The old crown–wood feedback is removed, but the sensitivity claim is overstated and unbounded wood accumulation remains.**  
   **Where:** DESIGN-2 §§2–3.

   For fixed, defined topology and retirement times,
   \[
   D=2\sqrt{\lambda\sum_j\bar\sigma(t_j)R(t_j)^2}.
   \]
   This has no wood-to-reach feedback. With bounded positive sapwood and fixed \(N\), however,
   \[
   A(t)\sim S_\infty t/N,\qquad D(t)\propto\sqrt t.
   \]
   Trunk diameter remains unbounded. That is accumulation, not the first design’s amplifying crown loop.

   The trait sensitivities are:

   | Trait | Diameter response under fixed allocation and retirement times |
   |---|---|
   | \(\lambda\) | Exact elasticity \(1/2\); +10% gives **+4.88%** diameter |
   | Uniform multiplier on all \(\sigma\) values | Same |
   | \(r_0\) | Weighted mean of \(x/(e^x-1)\), between 0 and 1 |
   | \(R_{\max}\) | Weighted mean of \(1-x/(e^x-1)\), between 0 and 1 |
   | \(N\) | Approximately elasticity \(-1/2\) late in life; finite-age response depends on historical sampling and age-class transitions |
   | \(H_{\max},s_0\) | No direct crown effect; indirect effect through birth heights and the leaf-weighted \(\sigma\) |
   | Branch count, azimuth, fork rate, chance | Unspecified because allocation and event rules are incomplete |
   | Limb angle | No direct effect on E2’s already-horizontal reach; remaining consumers are unspecified |
   | Wood stiffness/density, extinction, compensation threshold | No consumer in E1–E4 |

   Here \(x=r_0t_j/R_{\max}\), and the weights are proportional to \(\bar\sigma R^2\). The simple radius elasticities assume allocation does not change. With the required leaf-weighted coefficient, additional allocation derivatives enter.

   Thus bounded smooth sensitivity can be shown for a restricted version. It cannot be claimed for every trait in the actual specification, particularly across birth, ownership, death or \(N\)-class changes.

9. **Section 6 still omits unsourced constants and structural choices that determine the result.**  
   **Where:** DESIGN-2 §§2–6; retained inputs from DESIGN §3 and the requested §8a.7–8 conventions.

   Beyond its listed estimates, the omissions are:

   - **\(\lambda=3.5\)** for this oak, and transfer of the single Nowak evaluation to a constant **1.8** across its lifetime.
   - The circular footprint defined by the oldest limb’s reach, complete angular coverage, and equality of tree age with oldest-limb age in §4.
   - The identification of every limb’s reach asymptote with a whole mature crown’s radius.
   - Zero initial height/reach, the age origin, and the identification of measured young extension with the exponential’s initial derivative. Listing “exponent 1” does not cover those choices.
   - Exclusive annular leaf ownership, angular sectors, successor selection, terminal-disk ownership and same-age tie handling.
   - Death at exactly zero exclusive area, including any numerical tolerance that might make it happen.
   - Fixed-age sapwood retirement, no disused-pipe stock, fractional-ring handling, retirement boundary conventions and the claim that annual rings equal \(S/N\).
   - Turning German oak age-class **mean ring counts** into a deterministic schedule for this oak, and choosing tree age versus limb age.
   - Linear interpolation of \(\sigma\), endpoint clamping, substituting limb-base height for measured whole-tree canopy height, and leaf-weighted aggregation.
   - Holding spruce \(\sigma\) constant despite its source’s size dependence.
   - A constant branches-per-year value independent of annual shoot length, plus integerization and birth timing.
   - The retained oak fork probability and the handling of replacement leaders.
   - Any retained universal golden-angle placement and the particular spruce angle **1.5 rad**. The new document does not settle which old placement conventions survive.
   - If still intended, dead-wood persistence and exact area-preserving junctions. They are not defined by E1–E4; the original section containing them is replaced.
   - Converting section area to a circular diameter and comparing a basal section with White’s diameter at 1.3 m without a taper or bark convention.

   The removed mechanics and light constants need not be relisted. The choices above remain active, or remain unresolved prerequisites for the outputs claimed.

The second design is sounder only in removing the crown–leaf–wood amplification loop; it is still not a closed, universally applicable specification. Its mortality claim is mathematically false under its own reach law, its allocation is incomplete, and its wood accounting becomes nonphysical under changing lifetimes or falling leaf. I would trust **E2 least**: it makes an unsourced universal claim about individual limbs, determines the entire crown and mortality ordering, and excludes measured dependence on illumination, developmental position and changing geometry.