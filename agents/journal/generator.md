# generator journal

## 2026-12-01: middle name rate

Real NC voter records lack a middle name 7.9% of the time; registry had
41.5% because the population gave only 60% of people one. Raised the shared
`middle_name_rate` from 0.6 to 0.94 in registry, mixed, clean, and noisy
(lookalike left at 0.4). Dev realism 0.8899 -> 0.9102. Remaining middle name
gaps: real two-record pairs disagree (5%) or differ by initial/close (7%)
far more than generated, and real has many 1-3 letter middle names.
Next candidates: birth decades (no voters born before 1940 or adults-only
filter for 2010s+), street/city/zip agreement (real people move more).

## 2026-12-01: registry records only adults

Real NC voters are born no later than 2008 (about 17 at observation); the
registry observed toddlers born in the 2010s and 2020s (8% of records).
Added a source `min_age` (default 0, so other sources are unchanged) and set
it to 17 for registry; people too young for a source's window get no record
from it. Dev realism 0.9102 -> 0.9127, birth_decade gap 0.288 -> 0.204.
Remaining birth_decade gap: real has many voters born before 1945 (heads
are drawn at most 80 years old) and fewer born in the 1990s.

## 2026-12-01: registry is two snapshots

The real data pairs each voter's 2016 record with today's, a 9-year gap;
the registry drew years uniformly from 2015-2025, so a person's records were
about 3.7 years apart and agreed on street far too often (26% different vs
60% real). Added a source `snapshots` flag: records alternate between the
window's first and last year. Registry window is now [2016, 2025]. Picking
the snapshot at random per record made it worse (0.9119), since half the
pairs shared a year. Alternating: dev realism 0.9127 -> 0.9219; street
0.346 -> 0.193, city 0.297 -> 0.219, zip 0.192 -> 0.105. Worse:
surnames_at_shared_address 0.122 -> 0.187, state 0.100 -> 0.172 (moves
across states; real has none, only one-missing). Next candidates: moves
should stay in state, phone agreement, birth decades before 1945.

## 2026-12-01: moves stay in state (discarded)

About 15% of US moves cross a state line (CPS); the generator sent 40% of
moves to a random national city, so 17% of registry pairs disagreed on
state while real NC pairs never do. Tried: of the 40% that leave the city,
62.5% pick a city in the same state. Dev realism 0.9219 -> 0.9216. State
gap 0.172 -> 0.074, but city 0.219 -> 0.263 and zip 0.105 -> 0.149: the
gazetteer has 43 cities and most states have one or two, so staying in
state mostly means staying in the same city and zip prefix. Real pairs
differ on city 34% of the time. Next: a richer gazetteer (many towns per
state, with distinct zip prefixes) first, then retry in-state moves.

## 2026-12-01: voters withhold phone persistently

Real NC voter pairs have phone missing from both records 46% of the time,
one 22%, neither 31%: whether a voter gave a phone is a per-person choice
that persists across snapshots. The registry dropped phone independently
per record at 50% (25% both, 50% one). Added a source `withheld` map, drawn
once per person and source; registry withholds phone for 43% and drops it
per record at 26%. Dev realism 0.9219 -> 0.9297, agreement/phone 0.255 ->
0.094, missing/phone 0.088 -> off the top list. Remaining phone gap: when
both are present, real pairs differ 41% of the time vs 22% generated
(phone_change_rate too low for a 9-year gap). Next candidates: phone change
rate, richer gazetteer then in-state moves, birth decades before 1945.

## 2026-12-01: mortality (discarded)

Real 2016 snapshot records include many voters born 1915-1940 who are gone
today (snapshot records outnumber current ones); heads were drawn at most
80 years old in 2025 and nobody died. Tried: heads born up to 105 years
before the end year, each person dies by a Gompertz hazard
exp(-10.2 + 0.09 age), and sources do not observe people after death
(snapshot pairs lose their current record). birth_decade 0.203 -> 0.124,
but surnames_at_shared_address 0.186 -> 0.224 and residents_per_address
rose to 0.072 (more widowed single-resident addresses). Dev realism seed 7
0.9297 -> 0.9294, seed 8 0.9305 -> 0.9294, seed 9 0.9297 -> 0.9290.
Shared-address stats need unrelated co-residents (apartments, roommates)
first; retry mortality after that. Real 1899 birth years (0.5% of records)
are a placeholder date.

## 2026-12-01: landline follows the address

A landline number belongs to the line at an address, so a household that
moves gets a new one; the household landline never changed, so the 15% of
people on it kept one number for life. Now each move assigns a new landline.
Real pairs with both phones present differ 41%; generated 22% before. Dev
realism seed 7 0.9297 -> 0.9305, seed 8 0.9305 -> 0.9301, seed 9 0.9297 ->
0.9305; agreement/phone 0.094 -> 0.065-0.071 on all three. Remaining phone
gap is mobile churn over 9 years. Next candidates: unrelated co-residents
(then retry mortality), richer gazetteer then in-state moves.

## 2026-12-01: voters register a middle initial

Real NC records have a one-letter middle name 11.7% of the time vs 2.1%
generated, and it persists: 6% of real pairs have an initial in both
snapshots. Initials came only from per-record noise (2%). Added a source
`middle_initial` rate drawn once per person and source; registry uses 0.10
(0.06 and 0.08 also helped, less). Dev realism seed 7 0.9305 -> 0.9334,
seed 8 0.9301 -> 0.9327, seed 9 0.9305 -> 0.9334; length/middle_name 0.168
-> 0.074. Remaining middle name gaps: real 2-3 letter middle names (LEE,
ANN, RAY, MAE, KAY, SUE, JO) are 7.9% vs 2% generated, because middle names
are drawn from the first name table; real pairs also differ outright 5%.
Next candidates: a middle name distribution, unrelated co-residents (then
retry mortality), richer gazetteer then in-state moves.

## 2026-12-01: filler middle names

Real NC middle names concentrate on short filler names given mostly as
middles (LEE, ANN, MARIE, LYNN, WAYNE, RAY, ALLEN, JEAN, RENEE, MAE, KAY,
SUE): 3-letter middles are 7.8% of real vs 1.9% generated. Middle names
came only from the first name table. Added a hand-written `middle_names.txt`
table by sex and a population `filler_middle_rate`; 30% of middle names
come from it. A table of only short fillers overshot 3-4 letter lengths and
lost 5-9 letter ones (rate 0.5: 0.9321, 0.7: 0.9297); adding common long
middles (Elizabeth, Nicole, Michelle, Edward, Alexander) fixed that. Dev
realism seed 7 0.9334 -> 0.9347, seed 8 0.9327 -> 0.9344, seed 9 0.9334 ->
0.9349; length/middle_name 0.074 -> off the top list (rate 0.4 slightly
worse). Next candidates: unrelated co-residents (then retry mortality),
richer gazetteer then in-state moves, first name concentration (0.11).

## 2026-12-01: removed voters

9.3% of real 2025 NC records are voters removed from the rolls: street
REMOVED and no phone, city, state, or zip. Real records never miss an
address otherwise. That is the 10% "one missing" on real city, state, and
zip pairs; generated addresses instead went missing at random 2% per record.
Added a source `removed` rate drawn once per person and source, applied to
the last snapshot; registry uses 0.08 (0.09 and 0.10 slightly worse) with
address missing rates set to 0. Zeroing address missingness alone: 0.9314.
Dev realism seed 7 0.9347 -> 0.9359, seed 8 0.9344 -> 0.9372, seed 9 0.9349
-> 0.9365; agreement/zip 0.096 -> 0.092, street 0.194 -> 0.162. Real removals
skew old (deaths) and young (moved away); removal here is age-blind and
could later be tied to mortality and out-of-state moves. Next candidates:
unrelated co-residents (then retry mortality), richer gazetteer then
in-state moves, first name concentration.

## 2026-12-01: out-of-state movers removed (discarded)

Real NC pairs never change state (exact 90%, one missing 10%); generated
pairs differ in state 17% of the time because 40% of moves go to a random
city in a 43-city national table. Tried: a source `single_state` flag that
marks a registry voter removed in the last snapshot when their state
differs from the first snapshot, with the residual `removed` rate lowered.
agreement/state close went to 0, but nearly all city changes are
interstate, so city "different" fell 0.18 -> 0.01 against 0.34 real, and
removed records rose to 20%. Dev realism seed 7 0.9359 -> 0.9120 (removed
0.03), 0.9097 (0.05), 0.9065 (0.08); seeds 8 and 9 alike. Needs a richer
gazetteer with many towns per state and mostly in-state moves first; then
retry. Pairs with both records in 2025 also give 2% "both missing" when
both are removed, which real snapshot pairs never show.

## 2026-12-01: local moves over a richer gazetteer

Real NC pairs change city 34% of the time and never change state; zip
prefixes agree but zips differ 17%. Generated pairs changed city only 18%
and state 17%: the 43-city table had one to four cities per state, and 40%
of moves went to a random city nationwide. Replaced it with about 300
cities and towns, 5 to 60 per state, with populations and zip prefixes.
A move stays in the city 40%, else goes to another town (excluding the
current one) sharing the zip prefix 50%, else in the same state 80%, else
anywhere. Without excluding the current city, city changes fell to 14%
(0.9376). Dev realism seed 7 0.9359 -> 0.9446, seed 8 0.9372 -> 0.9441,
seed 9 0.9365 -> 0.9444; agreement/state off the top list, agreement/zip
off it, agreement/city 0.207 -> 0.125 (different 26% vs 34% real). Staying
in the city 30%: 0.9440/0.9449/0.9450, mixed, kept 0.4. Interstate moves
are now 6% of moves and give 3.4% "close" state pairs; retry removing
out-of-state movers from the registry next.

## 2026-12-01: out-of-state movers removed, over the richer gazetteer (discarded)

Retried after the gazetteer change: a source `single_state` flag marks a
registry voter removed in the last snapshot when their state differs from
the first snapshot. agreement/state close 688 -> 0, but city "different"
fell 5270 -> 4846 (real 6815) since interstate moves are city changes, and
agreement/city went 0.125 -> 0.138. Dev realism by residual `removed` rate,
seeds 7/8 (baseline 0.9446/0.9441): 0.08 0.9416/0.9425, 0.06 0.9426/0.9429,
0.04 0.9437/0.9445 (seed 9 0.9434 vs 0.9444), 0.03 0.9436/0.9445, 0.02
0.9439/0.9442. Neutral at best. City change remains too rare, so state
agreement is not worth city realism until in-state moves change city more.
Pairs where both records fall in 2025 give "both missing" 2% (real 0):
real pairs are exactly one 2016 and one 2025 record. Next candidates:
unrelated co-residents (surnames_at_shared_address 0.187, then retry
mortality), first name concentration (0.110), each person's records
spanning both snapshots.

## 2026-12-01: unrelated housemates

Real NC shared addresses carry all different surnames 33% of the time
(generated 21%), and 46% of real addresses have one voter vs 49%. Sampled
real cases are mostly unmarried couples and young roommates near the same
age, 30% same-sex. Households only held a head, a partner, and children
with the head's surname. Added a population `roommate_rate`: a household
without a partner gets an unrelated adult of either sex within 8 years of
the head, with their own surname. Dev realism by rate, seeds 7/8 (baseline
0.9446/0.9441): 0.2 0.9478/-, 0.3 0.9488/0.9491, 0.4 0.9495/0.9492, 0.5
0.9488/0.9487 (overshoots 2-resident addresses 0.44 vs 0.37); kept 0.4,
seed 9 0.9444 -> 0.9501. surnames_at_shared_address 0.187 -> off the top
list; residents_per_address 0.07 remains (too few 3-resident addresses).
Next candidates: retry mortality (birth_decade 0.193) now that shared
addresses have unrelated co-residents, first name concentration (0.109).

## 2026-12-01: mortality, retried after housemates

Real dev entities born in the 1920s appear only in the 2016 snapshot 91%
of the time (1930s 65%, 1960s 45%): old voters die and are purged. Heads
were drawn at most 80 years old and nobody died. Retried the discarded
mortality: heads up to 105, a Gompertz hazard exp(-10.2 + 0.09 age) from
the start year, and no observation in or after the death year. Moving a
dead voter's 2025 record to 2016 gave snapshot pairs in the same year and
hurt street agreement 0.156 -> 0.201 (seed 7 0.9492); dropping it instead
keeps every real-like pair one 2016 and one 2025 record. Dev realism seed 7
0.9495 -> 0.9519, seed 8 0.9492 -> 0.9507, seed 9 0.9501 -> 0.9515;
birth_decade 0.193 -> 0.113. surnames_at_shared_address returned at 0.085
(widowed single residents). Still too young: 1990s 16.5% vs 11.5% real,
2000s 10% vs 5.7%, nothing before 1920 vs 2% real. Next candidates: first
name concentration (0.104), age-linked removal (real removals skew old and
young), too many 5+ resident addresses.

## 2026-12-01: generational suffixes

Real dev records carry a suffix 5.3% of the time (generated 0.5%), almost
all men: about 11% of male records, JR 64%, III 14%, SR 13%, II 7%, IV 2%,
fairly flat across birth decades. Only in-household juniors and half their
fathers got one. Added a population `suffix_rate`: any man gets a suffix
from that table. Dev realism by rate, seeds 7/8 (baseline 0.9519/0.9507):
0.10 0.9537/0.9540, 0.13 0.9542/0.9542, 0.16 0.9535/0.9539; kept 0.12
(11% of records after registry loss), 0.9537/0.9544, seed 9 0.9515 ->
0.9544. agreement/suffix 0.055 -> 0.019, missing/suffix 0.048 -> 0.007.
Pairs with a suffix have one missing 45% vs 18% real: the registry's 0.3
suffix missing rate implies about 0.1. Next candidates: that rate, sex "U"
(4.4% of real records, never generated), first name concentration.

## 2026-12-01: unknown sex recorded as U

Real dev records carry sex U 4.4% of the time (generated never; sex was
blank at the 2% default missing rate), and 4.9% of pairs have one U against
a known sex. U is far commoner in 2025 records (8.8%) than 2016 (1.1%) and
rises with youth (2025: 3% for 1940s births, 14% for 1990s), and pairs are
U in both records 0.65% of the time, so it is partly a lasting choice.
Added a source `unknown` map giving the code written for a missing field;
the registry writes sex U, with a per-record missing rate m and a withheld
rate w. Seed 7 by m/w (baseline 0.9537): 0.035/0.007 0.9560 (close pairs
1349 vs 983 real), 0.025/0.015 0.9564, 0.02/0.02 0.9562, 0.015/0.025
0.9559, 0.03/0.015 0.9564, 0.028/0.017 0.9565 (U 2174 vs 2217, close 1057);
kept 0.028/0.017, seed 8 0.9544 -> 0.9572, seed 9 0.9544 -> 0.9572. Not
modeled: the year and age dependence of U. Next candidates: real voters
are 53% female among known sex vs 50%, suffix missing rate, first name
concentration.

## 2026-12-01: rare first names

Real dev first names fall outside the 1000 commonest 20% of the time
(generated 10%), and 3.5% of real records carry a name seen once. Half of
that real tail is in the SSA lists, half not (foreign names, inventive
spellings). The SSA top 1000 per year leaves out 4% to 30% of births, most
for girls born since 1970, and the generator dropped that mass. The build
script now writes it as a `*` row per decade and sex, and a draw landing
there takes a name uniformly from every first name of that sex. No new
knob. concentration/first_name 0.104 -> 0.032 (rest 0.10 -> 0.18 vs 0.20).
Dev realism seed 7 0.9565 -> 0.9591, seed 8 0.9572 -> 0.9591, seed 9
0.9572 -> 0.9595. Next candidates: surname concentration (0.052, too few
top-100 surnames: NC is heavier in Smith, Johnson, Williams), 53% female
among known sex, suffix missing rate.

## 2026-12-01: men register less (discarded)

Real dev voters are 53.5% female among known sex at every birth decade
(1940s 53.5%, 1970s 54%, 1990s 53%), so it is registration, not mortality;
generated 50%. Tried a registry `unregistered_men` rate drawn once per
person: such men get no registry record. Dev realism seed 7 (baseline
0.9591) by rate: 0.10 0.9579, 0.13 0.9589, 0.16 0.9587; seed 8 at 0.13
0.9591 -> 0.9581. sex 0.031 left the top list, but dropping men leaves
more single-voter addresses: surnames_at_shared_address 0.078 -> 0.090,
residents_per_address rose to 0.055. Household structure already matches
real voter-visible addresses, so the female surplus would need balancing
there first. Next candidates: surname concentration (0.052), suffix
missing rate, agreement/street (0.160).

## 2026-12-01: maiden name as middle name

Real dev snapshot pairs disagree outright on middle name 5% of the time
(generated 0.05%), nearly all women: AMANDA KATHRYN SIGMON -> AMANDA
SIGMON MARKHAM. When the surname changed, the new middle is the old
surname 64% of the time; with an unchanged surname women still switch
between a given middle and a surname-like one, toward the surname twice as
often as away. Added a source `maiden_middle` rate drawn per record: a
person whose surname changed writes their birth surname as middle name.
Seed 7 (baseline 0.9591) by rate: 0.6 0.9595, 0.8 0.9601, 0.95 0.9600;
drawn once per person and source instead: 0.6 0.9590, 0.8 0.9587, since
real voters married before 2016 still switch. Kept 0.8 per record, seed 8
0.9591 -> 0.9602, seed 9 0.9595 -> 0.9605; agreement/middle_name 0.072 ->
0.029 (different 1163 vs 1005 real, close 853 vs 1400). Only partners of a
household head ever change surname, so female heads and daughters never
marry. Next candidates: marriage for more women, surname concentration
(0.056), agreement/street (0.158).

## 2026-12-01: one record per voter per snapshot

Real dev voters have 1 record 66%, 2 records 30%, 3 or more 5%; a current
(2025) record never repeats, and extra records are duplicate 2016
registrations, so about 90% of real pairs span the two snapshots.
Generated persons drew a geometric record count (3 or more for 25%) and
alternated snapshots, so persons with 3+ records and voters too young for
2016 gave same-year pairs, about a quarter of all pairs, which agree on
address: street different 45% vs 60% real. A snapshot source now gives a
person at most one record per snapshot; each record past the second is a
first-snapshot duplicate with a new source `duplicate` probability, else
dropped. Seed 7 (baseline 0.9601) by rate: 0.1 0.9665, 0.25 0.9674, 0.4
0.9669; kept 0.25, seed 8 0.9602 -> 0.9670, seed 9 0.9605 -> 0.9673.
agreement/street 0.158 -> 0.045, city 0.120 -> 0.047, and the both-missing
city/zip pairs (two removed current records) are gone. agreement/zip rose
to 0.101 (different 30% vs 24% real, exact 42% vs 49%): moves to a new
address in the same town draw a new zip too often. Next candidates: zip
kept on in-town moves, birth_decade (0.090), surname concentration (0.072).

## 2026-12-01: zips belong to cities, in-town moves stay near

Real dev pairs at a new street in the same city keep the zip 62% of the
time (generated 7%): each zip was drawn uniformly from the 99 under the
city's prefix. Real cities own a few zips, about one per 35000 people
(Charlotte 26, Raleigh 15, Chapel Hill 4), and moves are local: keep rate
is 73% in cities with 2 or 3 zips, 53% with 4 to 6, 37% with 7 to 12, 29%
above, which fits a 30% to 45% chance of staying in the zip plus a uniform
draw. Each city now owns a block of zips sized by population, and an
in-town move keeps the old zip with probability SAME_ZIP. Seed 7 (baseline
0.9674) by SAME_ZIP/people per zip: 0.3/35k 0.9683, 0.4/35k 0.9681,
0.5/35k 0.9690, 0.6/35k 0.9680, 0.3/50k 0.9685, 0.5/50k 0.9680. Kept
0.4/35k as the real estimate, seed 8 0.9670 -> 0.9686, seed 9 0.9673 ->
0.9688; agreement/zip 0.101 -> 0.062, in-town keep 44%. The rest of the
gap is that real NC has many one-zip towns (45% of records) while
cities.txt has no town under 9000 people. Next candidates: small towns in
cities.txt, birth_decade (0.091), surnames_at_shared_address (0.082).

## 2026-12-01: registry requires name and birth date

Real dev records never lack a first or last name and lack a birth year 5
times in 50000 (0.01%); NC registration requires them. The registry left
each blank at the 2% default missing rate, so 4% to 5% of generated pairs
had one missing on first name, last name, and birth year (real about 0).
Set the registry's missing rate for first_name, last_name, and dob to 0.
Dev realism seed 7 0.9681 -> 0.9740, seed 8 0.9686 -> 0.9749, seed 9
0.9688 -> 0.9746. agreement/first_name 0.060, last_name 0.058, and
birth_year 0.047 left the top list. Real first name pairs still differ
outright 132 times vs 3 generated, while generated close (typo) is 535 vs
139. Next candidates: small towns in cities.txt (agreement/zip 0.065),
birth_decade (0.093), surname concentration (0.069), first name typo rate
vs real first name changes.

## 2026-12-01: small towns in cities.txt

39% of real dev current records give a mailing city outside the 62 NC
cities in cities.txt (Waxhaw, Raeford, Lincolnton, ... 678 names), and 97%
of those towns use one zip; overall 48% of real records are in one-zip
towns vs 2% generated, since cities.txt weighted only 1.3% of people into
cities under 35000. Appended about 840 real small towns: 130 NC towns
weighted from their real record counts, 10 to 50 per other state, each
capped at 35 (thousand) so it owns one zip. Small towns now hold about 17%
of people; matching real would need several thousand towns. Dev realism
seed 7 0.9740 -> 0.9745, seed 8 0.9749 -> 0.9754, seed 9 0.9746 -> 0.9744.
agreement/zip fell on every seed (0.065 -> 0.057, 0.069 -> 0.050, 0.068 ->
0.055) and agreement/city on seeds 8 and 9. The remaining zip gap is
close vs different (15% vs 19% real close): moves to a nearby town share
the prefix less often than real. Next candidates: more small towns, nearby
moves within the zip prefix, birth_decade (0.093), surname concentration
(0.070).

## 2026-12-01: placeholder birth year 1899 (discarded)

The real dev 2016 snapshot has birth year 1899 on 0.9% of records (2833,
0.53% of all records), never in the current file, and almost only for
voters absent from it: 1.7% of their snapshot records vs 0.04% for voters
who persist. These read as legacy registrations without a birth date,
later purged. Added a source `placeholder_dob` rate: a first-snapshot
record of a voter with no last-snapshot record (in the generator, one who
died) gets 1899-01-01. Dev realism seed 7/8/9: baseline 0.9745/0.9754/
0.9744 (mean 0.9748), 0.02 0.9757/0.9747/0.9747 (0.9750), 0.1 (1899 on
0.47% of records, the real share) 0.9749/0.9741/0.9742 (0.9744).
birth_decade barely moved (0.093 -> 0.089 at 0.1): its gap is
the age shape, not the 1890s bin, with 1990s 17.4% vs 11.5% real and
1910s to 1950s short. agreement/birth_year worsened 0.009 -> 0.014, as
generated snapshot-only voters (only the dead) often have duplicate
snapshot records that then disagree on year, while real ones are mostly
removed singletons. Next candidates: the age shape (uniform head ages
22 to 105 make too many voters born in the 1990s and too few before
1950), surnames_at_shared_address (0.065), surname concentration (0.070).

## 2026-12-01: registry covers one state (discarded)

Real dev pair records are all NC (current state blank only on removed
registrations), while 4.2% of generated pairs disagree on state: the
gazetteer is national, so households that move across a state line
between snapshots stay in the registry. Tried: in a snapshot source, a
household whose state differs between the first and last snapshot appears
in only one of them, chosen 50/50 per household (no duplicates). Dev
realism seed 7/8/9: baseline 0.9745/0.9754/0.9744 (mean 0.9748), new
0.9745/0.9749/0.9743 (0.9746). agreement/state close 4.2% -> 0 (0.042 ->
0.029, the rest is one missing 7.4% vs 10.3% real), but dropping those
pairs made addresses agree more: agreement/city 0.036 -> 0.058 (different
31.2% vs 34.1% real), street 0.042 -> 0.053, while zip improved 0.057 ->
0.038. Generated interstate moves are only about 6% of moves. Also found
while looking at birth_decade: real voters are 41% snapshot-only, 33% in
both, 26% current-only, vs generated 6%, 42%, 52%; generated current-only
voters come from a record count of 1 even when they were adult in 2016,
and real 2016 snapshot-only voters span all ages (moved away, purged),
while generated ones are only the dead. Real 2016 snapshot also has no
voter born after 1997 (1997 at a third), generated includes 1998 and 1999
(3.4% of 2016 records). Next candidates: snapshot presence from the
timeline (adult and in the registry at each snapshot) with leaving
registrants, the January 2016 age cutoff, surname concentration (0.070).

## 2026-12-01: dead voters linger in the 2016 snapshot

Real dev voters born in the 1900s and 1910s (8000 of 380000, 1.6% of
records with 1890s placeholders aside) are 98% to 99% 2016-only: aged 97
to 116 in 2016, they are dead registrations not yet purged. Generated had
none, since heads were at most 105 at the end year and the dead never
appeared after death. Heads now go up to 115, and a snapshot source's
`lingering` rate, drawn per person, keeps those who died before the first
snapshot in it. Dev realism seed 7/8/9: baseline 0.9745/0.9754/0.9744
(mean 0.9748); 115 alone 0.9751/0.9745/0.9751; 115 with 0.15
0.9752/0.9746/0.9752 (0.9750); 0.3 0.9752/0.9743/0.9751 (0.9749); 0.5
0.9735/0.9737/0.9736; 110 with 0.5 0.9754/0.9739/0.9752; 120 with 0.3
seed 7 0.9742. Kept 115/0.3, which matches the real 1910s count (588 vs
594 per 50000) where 0.15 gives about half. birth_decade 0.093 -> 0.054
(1920s still 1040 vs 1405, 1900s 33 vs 141), but surnames_at_shared_address
0.065 -> 0.078: older households have fewer roommates, adding to the
existing excess of one-surname addresses (62% vs 53% real). Next
candidates: surnames at shared address (more unrelated adults per
address), registration propensity by age (1990s 17% vs 11.5% real),
surname concentration (0.064).

## 2026-12-01: surnames follow NC voter demographics

Real dev records have Garcia, Rodriguez, Martinez at 0.05% to 0.08% each,
generated 0.3%, and Smith 1.21% vs 0.90%, Williams 0.90% vs 0.56%, Moore
0.46% vs 0.26%: surnames.txt is the national Census 2000 mix, 14% Hispanic
and 14% black by surname weight, while NC registered voters are about 2.5%
Hispanic and 22% black. Each surname count is now multiplied by its
per-race shares from the same fivethirtyeight file, reweighted from the
national mix to published NC voter shares (no dev fitting). Dev realism
seed 7/8/9: baseline 0.9752/0.9743/0.9751 (mean 0.9749), new
0.9752/0.9751/0.9753 (0.9752). concentration/last_name 0.064/0.070 ->
0.055/0.061 (seed 9 0.060), the rest is the top 1000 still short (rank >
1000 holds 54% vs 48% real). surnames_at_shared_address 0.078 -> 0.083 on
seed 7, seeds 8 and 9 flat: unrelated housemates share a common surname
by chance more often. Next candidates: surnames at shared address,
registration propensity by age (1990s 15.8% vs 11.5% real), agreement/zip
one missing (7.4% vs 10.3%).

## 2026-12-01: children of another parent

Real dev shared addresses have mixed surnames 13.5% of the time vs 10.1%
generated, and all different 33.4% vs 28.5%. Sampled real mixed
addresses are mostly blended families: a couple with a child or
grandchild of another surname (HOWELL grandparents with AIDAN HOLDER), a
single mother with children of two surnames, a wife who kept her name
with children taking the father's. Generated children always took the
head's surname. Added a population `other_parent_rate`: each non-junior
child takes, with that rate, one per-household surname of another
parent. Dev realism seed 7/8/9: baseline 0.9752/0.9751/0.9753 (mean
0.9752); 0.05 0.9759/0.9757/0.9759 (0.9758); 0.1 0.9769/0.9761/0.9768
(0.9766); 0.15 0.9770/0.9761/0.9766 (0.9766); 0.2 0.9765/0.9758/0.9768;
0.3 0.9744/0.9743/0.9752. Kept 0.1 (mixed 14.1% vs 13.5% real, 0.15
overshoots). surnames_at_shared_address 0.083 -> 0.022 on seed 7;
concentration/last_name 0.055 -> 0.064. residents_per_address still has
too few 3-resident addresses (9.3% vs 11.8%) and too many 5+ (2.9% vs
1.7%). Next candidates: household size (fewer large families, more
three-person ones), registration propensity by age, agreement/zip one
missing (7.4% vs 10.3%).

## 2026-12-01: adult children leave home (discarded)

Real dev addresses with 3 residents are 11.8% vs 9.3% generated and 5+
are 1.7% vs 2.9%. Counting residents born 18+ years after the oldest,
generated 5+ addresses hold 4+ such children 57% of the time vs 35% real,
and 3-resident addresses 2 children 33% vs 22%: generated children never
leave. Tried a population `leave_rate`, a yearly hazard from age 18 of
moving to an own address near the household (then moving at move_rate,
own phone instead of the landline). Dev realism seed 7/8/9: baseline
0.9769/0.9761/0.9768 (mean 0.9766); 0.15 0.9658/0.9658/0.9660; 0.05
0.9690/0.9689/0.9696; 0.02 0.9731/0.9733/0.9727. residents_per_address
0.031 -> 0.282 at 0.15 (1 resident 74% vs 45.8% real), 0.157 at 0.02:
every leaver is a new one-person address, while young adults already
come from their own generated households. Leaving only works if leavers
join or replace households (a population of people placed into
addresses, not independent households). Next candidates: fewer large
families (children_mean shape: geometric gives too many 4+), registration
propensity by age, agreement/zip one missing (7.4% vs 10.3%).

## 2026-12-01: registry name typos carry forward

Real dev pairs differ in first name by spelling or close variant 0.7% of
the time (139 per 20000) and in last name 0.25% (50), while generated were
2.9% (578) and 2.0% (396): the registry's 0.01 typo rate was drawn per
record, so each snapshot had its own misspelling. Real 2016 and current
records are the same registration carried forward, so a misspelled name
stays misspelled. A snapshot source's first and last name typo is now
drawn once per person and source. Dev realism seed 7/8/9: baseline
0.9769/0.9761/0.9768 (mean 0.9766); all typed fields persistent
0.9767/0.9765/0.9768 (0.9767; zip, street, phone, middle close dropped
where real already has more); names only 0.9776/0.9765/0.9776 (0.9772).
first_name close 578 -> 196, last_name close 396 -> 0. Real first names
still differ outright 132 times vs 0: nicknames (DANIEL/DAN, 365 of 114149
real pairs) and going by the middle name (DONALD ELLIS/ELLIS, 190); first
initials are 29 real vs about 190 generated from the 0.02 initial noise.
Next candidates: registry nicknames and middle-name-as-first, first
initial rate, birth_decade (0.058), surname concentration (0.061).

## 2026-12-01: two middle names

Real dev middle names are 10+ letters 2.4% of the time vs 0.9% generated.
Most of the gap is two-word middles (ANN MARIE, LEIGH MARIE, ROBERT
LAWRENCE), which generated never had. In real pairs with an unchanged
surname, the same two-word middle shows in both snapshots for 1.38% of
women and 0.6% of men. By birth decade that is about 1% of women and 0.2%
of men up to the 1960s, rising to 3.1% and 2.1% in the 1990s. Added a
population `double_middle_rate` (0.01): women get it, men a fifth of it,
plus one point per 15 years of birth after 1965, with the second name
drawn like the first. Generated two-word middles: 1.39% women, 0.76% men.
Dev realism seed 7/8/9: baseline 0.9776/0.9765/0.9776 (mean 0.9772), new
0.9785/0.9774/0.9771 (0.9777). length/middle_name 0.044 -> 0.036 (10+ 438
-> 794 vs 1206 real); seed 9's dip comes from address stats moving with
the RNG stream. The rest of the 10+ gap is married women who write their
given middle plus their maiden name (NICOLE HATCH after HATCH -> COZORT,
338 real pairs), where `maiden_middle` only replaces the middle. Next
candidates: maiden name appended to the given middle, registry nicknames
and middle-name-as-first, birth_decade (0.060).

## 2026-12-01: given middle kept before the maiden name

Real dev married women sometimes write their given middle followed by
their birth surname (NICOLE -> NICOLE HATCH after HATCH -> COZORT).
Among female pairs, the middle becomes given + old surname on a surname
change 0.25% of the time (146, vs 1659 that switch to the bare surname),
and a stable given + surname middle shows in both snapshots for 0.57%;
generated had neither, as `maiden_middle` only replaces the middle. Added
a source `maiden_appended` rate, drawn once per person and source: when
the maiden middle applies and the person has a given middle, it is kept
before the surname. Dev realism seed 7/8/9: baseline 0.9785/0.9774/0.9771
(mean 0.9777); 0.05 0.9786/0.9775/0.9772; 0.1 0.9787/0.9776/0.9775
(0.9779); 0.15 0.9787/0.9776/0.9775; 0.2 0.9787/0.9775/0.9774; 0.3
0.9780/0.9768/0.9776. Kept 0.1 (on change 0.34% vs 0.25% real).
length/middle_name 0.036 -> 0.031, agreement/middle_name 0.033 -> 0.032
on seed 7. Stable given + surname is 0.25% vs 0.57% real: few generated
women changed surname before 2016. Real women whose surname changed keep
the same middle 57% of the time vs 17% generated, so `maiden_middle` per
record may be too high for recent marriages. Next candidates: marriage
for more women (female heads and daughters), registry nicknames and
middle-name-as-first, birth_decade (0.060).

## 2026-12-01: registrants depart before the last snapshot (discarded)

Real dev entities are 41.1% snapshot-only, 33.2% in both, 25.7%
current-only; generated 9.8%, 40.6%, 49.6%, because a one-record person
always lands in the current snapshot. So real records are 58% 2016, 42%
current, generated 41% and 59%, which feeds birth_decade (1990s 7957 vs
5727 real per 50000). Tried a snapshot source `departed` rate, drawn once
per person adult at the first snapshot: their record is in the first
snapshot only (moved out of state, purged), extra records only as 2016
duplicates. Dev realism seed 7/8/9: baseline 0.9787/0.9776/0.9775 (mean
0.9779); 0.3 0.9742/0.9742/0.9743; 0.1 0.9763/0.9766/0.9770. At 0.3
birth_decade did not improve (0.060 -> 0.063, 1990s 7693): young
departed people still show in 2016. agreement/street 0.046 -> 0.101
(exact 9569 vs 7556 real) and city/zip worsened, since departed pairs are
same-snapshot duplicates; residents_per_address 0.027 -> 0.047. Also
found: heads are born at most end - 22, so 2004-2008 cohorts are half
size in the current snapshot (about 450 a year vs 950); heads from 18
gave 0.9770/0.9782/0.9776, birth_decade 0.060 -> 0.077, as total 2000s
already match only because current records are overrepresented. Real
2016 records fall from 4400 a year (1985-1990) to 3300 (1991-1994), 2089
(1996), 1079 (1997), none after; generated are flat through 1999. Next
candidates: registration lag for young adults in the first snapshot with
the 2016 age cutoff, then retry departures without duplicates and the
head age, registry nicknames and middle-name-as-first.

## 2026-12-01: young adults register late for the first snapshot (discarded)

Real dev 2016 records thin out for young adults. Relative to the 1980s
level (about 4400 a year), the 2016 counts by derived birth year are 0.83
for 1991, 0.76 for 1994, 0.59 for 1995, 0.49 for 1996, 0.25 for 1997,
and zero after. Current records stay flat through 2003 and only fall to
0.58 by 2008, which matches near-complete registration since automatic
DMV registration. Generated 2016 records stay flat through 1999. Tried a
snapshot source `registration_lag`: a geometric delay in years after
min_age, drawn once per person and source, so a person is in the first
snapshot only once registered (the current snapshot was unchanged). Dev
realism seed 7/8/9: baseline 0.9787/0.9776/0.9775 (mean 0.9779); 0.5
0.9772/0.9781/0.9777 (0.9777); 0.6 0.9768/0.9769/0.9780; 0.7
0.9772/0.9778/0.9774 (0.9775); 0.8 0.9778/0.9770/0.9779 (0.9776). At
0.7 on seed 7, birth_decade went 0.060 -> 0.052 (1990s 16.0% -> 15.0% vs
11.5% real). The agreement stats got worse: street 0.046 -> 0.057 (exact
42.4% -> 43.5% vs 37.8%), city 0.034 -> 0.046, and phone 0.036 -> 0.041.
Taking young movers out of pairs leaves pairs of older people, who rarely
move. Generated moves do not depend on age (street different 56.8% vs 60%
real), so retry the lag after making moves age-dependent (young adults
move most). Next candidates: age-dependent move rate, then registration
lag, then registry nicknames and middle-name-as-first.

## 2026-12-01: moves depend on the head's age (discarded)

Real dev pairs change street by birth decade in a U shape: 1920s 0.89,
1930s 0.65, 1940s 0.46, 1950s 0.42, 1960s 0.47, 1970s 0.59, 1980s 0.77,
1990s 0.78 (annual hazard about 0.15 at 25-35, 0.06 at 55-75, 0.2 past
90). Generated is flat at 0.60-0.65 from the 1930s on, since households
move at a constant move_rate. Tried scaling move_rate per year by a
piecewise-linear factor of the head's age (1.6 at 20, 1.5 at 35, 0.95 at
45, 0.7 at 55, 0.6 at 65, 0.65 at 75, 1.1 at 85, 2.2 at 95). Dev realism
seed 7/8/9: baseline 0.9787/0.9776/0.9775 (mean 0.9779); full shape
0.9778/0.9774/0.9776 (0.9776); move_rate 0.11/0.12/0.13 with it on seed 7
0.9783/0.9760/0.9737; half-strength shape (1.3 at 20 down to 0.8 at 65,
1.6 at 95) 0.9778/0.9783/0.9778 (0.9780, within noise). With the full
shape agreement/street exact went 42.4% -> 43.0% (37.8% real) and
city one missing 7.3% -> 6.4%; the generated 1950s still changed street
0.61 and the 1990s only 0.71. The shape does not reach people because a
move follows the head's age, not the member's: heads span 1910-2003 and
children are born 20-45 years after them, so many 1950s-1970s people are
grown children living with a 75-95 year old head, who moves most. Real
grown children leave, which the household model lacks (see the discarded
leaving-home entry). Next candidates: cap a child's stay in the parental
household (household heads young enough that children are minors), then
retry age-dependent moves and the registration lag; registry nicknames
and middle-name-as-first.

## 2026-12-01: wives take the husband's surname (discarded)

Real dev pairs change surname by birth decade for women 0.8% (1920s),
4.3% (1950s), 10.0% (1960s), 16.6% (1970s), 26.6% (1980s), 30.1% (1990s),
and for men 0.2% to 1.4%. Generated men changed as often as women (1.9%
in the 1940s, 10.8% in the 1990s): a partner always took the head's
surname, and heads are half women, so husbands of female heads took the
wife's name. Tried: a female head with a male partner takes his surname
at marriage and the children take it too. Generated men then changed
0.0% to 0.7%, women 2.1% to 18.5%. Dev realism seed 7/8/9: baseline
0.9787/0.9776/0.9775 (mean 0.9779), new 0.9777/0.9775/0.9774 (0.9775);
with shared_surname_rate 0.8 (in both profiles' population)
0.9753/0.9765/0.9762, 0.9 0.9745/0.9751/0.9743. Total surname changes
stayed 4.3% of pairs (7.6% real), since the same number of people marry,
and agreement/street moved 0.046 -> 0.054 on seed 7 (exact 8473 -> 8643
vs 7556 real) with agreement/middle_name 0.032 -> 0.033. Raising
shared_surname_rate pushed agreement/middle_name to 0.045: maiden_middle
0.8 per record makes too many changed women switch middles (real keep
the same middle 57%, generated 17%). The male fix is right but only pays
off once more women marry (daughters and single female heads) and
maiden_middle is lowered. Next candidates: marriage for daughters and
single female heads with maiden_middle retuned, then retry this; registry
nicknames and middle-name-as-first (0.12% and 0.18% of real pairs,
generated 0); registry first initial (real 0.03% of pairs, generated 1%
from noise.initial / 4).

## 2026-12-01: voters withhold the suffix persistently

Real dev pairs with a suffix in either snapshot have it in only one 18%
of the time (219 of 1222); generated 45% (543 of 1194), since the
registry dropped the suffix independently in 30% of records. A voter
either writes JR on the form or not, and both snapshots come from the
same registration. Moved most of it to `withheld`: suffix withheld for
10% of voters and missing for 10% of records. On seed 7
agreement/suffix went 0.018 -> 0.004 and missing/suffix 0.006 -> 0.001
(present 2346 -> about 2600 vs 2637 real). Dev realism seeds 7-12:
baseline 0.9787/0.9776/0.9775/0.9769/0.9785/0.9774 (mean 0.9778), new
0.9780/0.9780/0.9787/0.9782/0.9787/0.9786 (mean 0.9784). Seed 7 alone
dipped since the RNG shift moved street and city agreement. Next
candidates: generated pairs change state 3.8% (real 0, since NC drops
out-of-state movers), registry nicknames and middle-name-as-first (real
first_name different 0.66% of pairs, generated 0), birth year missing
215 generated vs 5 real.

## 2026-12-01: the registry removes voters who leave the state (discarded)

Real dev pairs never change state: all 166303 pairs with a state on both
records say NC, since NC removes out-of-state movers (street REMOVED, no
state), 3.9% of real records. Generated pairs change state 1511 of 40608
times on seed 7, and 4.7% of records are removed. Tried: a snapshot
source marks the last-snapshot record removed when the household's state
differs from the first snapshot's, with `removed` lowered to compensate.
Dev realism seeds 7-12: baseline mean 0.9784; removed 0.08 mean 0.9773,
0.05 0.9777, 0.04 0.9779 (0.9775/0.9777/0.9781/0.9781/0.9785/0.9775),
0.02 0.9774. At 0.04 on seed 7 state changes went to 0, agreement/state
0.041 -> 0.026 and agreement/zip 0.061 -> 0.046, but agreement/street
0.053 -> 0.068, city 0.046 -> 0.058, and phone 0.039 -> 0.044: the
interstate movers were a large share of the pairs that change street,
and generated pairs already change street too rarely (exact 42.4% vs
37.8% real). Interstate moves are only 6% of generated moves (SAME_CITY,
NEARBY, SAME_STATE), and real in-state moves are more common, so retry
after raising in-state moves (age-dependent move rate once grown children
leave home). Next candidates: registry nicknames and middle-name-as-first,
birth year missing (215 generated vs 5 real).

## 2026-12-01: married women combine surnames

Real dev records carry a compound surname (hyphen or space) 1.9% of the
time, generated never; length/last_name 10+ was 5.1% real vs 3.0%. In
real pairs 80% of compound holders are women, and 7.7% of women whose
surname changed moved to a compound of the old and new name (birth
surname first 2:1, hyphen 55%); of those only 1 in 575 also wrote the
maiden name as middle, against 26% of plain changes. Added population
`compound_surname_rate`: a female partner taking the head's surname
combines it with her birth surname, and maiden_middle skips her. Applied
to all partners first, half the compounds went to men (husbands of female
heads take the wife's name) and 0.1 gave seeds 7-12 mean 0.9784, 0.15
0.9782. Women only: 0.08 mean 0.9783, 0.2 0.9785, 0.12
0.9783/0.9783/0.9788/0.9792/0.9791/0.9785 (mean 0.9787, baseline 0.9784).
On seed 7 at 0.12 compounds are 0.75% of records (95% women),
length/last_name 0.021 -> 0.012, agreement/middle_name 0.034 -> 0.025,
but concentration/last_name 0.059 -> 0.067: generated surnames already
put too many records in the rest bucket (26923 vs 23965 real), and
compounds land there. Next candidates: surname concentration (too few
records on top-1000 surnames), Hispanic double surnames from birth (the
male compounds, about 16% of real), registry nicknames and
middle-name-as-first.

## 2026-12-01: registry birth date typos stay valid dates

Generated registry records had 335 malformed birth dates on seed 7
(51940-01-01, 194-12-01, 200-207-27) from the generic typo, which inserts
and deletes characters, so 205 records read as missing a birth year (real
5) and agreement/birth_year one missing was 170 pairs vs 2 real. A
registry stores the birth date as a date, keyed once at registration.
In a snapshot source the dob typo is now drawn once per person and source
like name typos, and replaces one digit as long as the date stays valid.
Dev realism seeds 7-12: baseline 0.9783/0.9783/0.9788/0.9792/0.9791/0.9785
(mean 0.9787), new 0.9788/0.9785/0.9785/0.9796/0.9790/0.9792 (mean
0.9789). missing/birth_year 0.004 -> 0 and agreement/birth_year 0.009
left the list; generated pairs now always agree on birth year. Real pairs
differ by one year 0.4% of the time, but that comes from the 2016 file
giving age instead of a birth date (reference preparation), not from the
registry. Next candidates: surname concentration (top 1000 short), Hispanic
double surnames from birth, registry nicknames and middle-name-as-first.

## 2026-12-01: registry nicknames replace first initials

Real dev pairs disagree on first name 1.3% of the time: spelling 0.52%,
truncations (STEVE/STEVEN, VICKI/VICKIE) 0.29%, middle name as first
0.15%, table nicknames 0.12%, initials only 0.025%. Generated registry
pairs disagreed 1.04%, all from the first initial (`initial / 4`). In the
reference's agreement/first_name buckets real pairs are 0.69% close and
0.66% different; generated were 1.04% close and 0.01% different. Added
noise `first_initial` (default `initial / 4`, so other profiles are
unchanged) and set the registry to 0.0001 with nickname 0.015. Initials
removed alone: mean 0.9787; nickname 0.05 0.9781, 0.02 0.9786, 0.01
0.9792 (agreement/first_name unchanged at 0.007), 0.015
0.9792/0.9790/0.9783/0.9793/0.9795/0.9788 (mean 0.9790, baseline
0.9788/0.9785/0.9785/0.9796/0.9790/0.9792 mean 0.9789). At 0.015
agreement/first_name 0.007 -> 0.004 on every seed; seed 7 buckets close
0.29%, different 0.73%. Next candidates: close first-name variants
between snapshots (spelling, truncations, 0.4% short), middle name as
first (0.15%), surname concentration, Hispanic double surnames.

## 2026-12-01: registry addresses are validated, city and zip never mistyped (discarded)

Real dev pairs at the same street almost never differ in city (12 of
6080) or zip (9, all real reassignments like 27518/27511), and city
"close" is 10 pairs, all different towns (CHARLOTTE/SHALLOTTE) or format
(WINSTON SALEM). Generated pairs at the same street differ in city 392 of
21135 and zip 455 (DETROIT/EDTROIT, 93704/938704), city close 251: the
snapshot typo hits city and zip per record. Tried: snapshot sources skip
the typo on city and zip. Dev realism seeds 7-12: baseline
0.9792/0.9790/0.9783/0.9793/0.9795/0.9788 (mean 0.9790), new
0.9783/0.9790/0.9786/0.9794/0.9786/0.9793 (mean 0.9789). On seed 7 city
close 251 -> 1, but city exact 11684 -> 12092 (real 11113) and
agreement/city 0.041 -> 0.049, agreement/zip 0.056 -> 0.063, street
0.043 -> 0.056: the typos were standing in for address changes that
generated pairs make too rarely (street exact 42% vs 38% real). Retry
after pairs move more often. Next candidates: in-state move rate, surname
concentration (rest bucket 26989 vs 23965 real), sex ratio (53% female
real vs 50%), middle name as first.

## 2026-12-01: daughters marry and leave home (discarded)

Real dev pairs differ in surname 7.5% of the time (different 1511, close
50 per 20000), generated 4.2% (844, 2); over all 114149 real pairs,
whole-name changes are 5776 women vs 65 men, generated 436 vs 478, since
only partners of the head ever change surname. Tried population
`daughter_marriage_rate`: a daughter marries at 20 to 35, takes a random
surname (compound at compound_surname_rate), first staying at the
parental address, then moving to her own address near it (own moves at
move_rate, no landline). Dev realism seed 7/8/9: baseline
0.9792/0.9790/0.9783 (mean 0.9788); 0.7 staying home
0.9737/0.9741/0.9744 (surnames_at_shared_address 0.138); 0.7 leaving
0.9748/0.9744/0.9753; 0.3 leaving 0.9770/0.9775/0.9774. At 0.7 leaving,
last_name different rose to 1189 but residents_per_address went to
0.122 (married daughters live alone, without a husband), agreement/
middle_name 0.027 -> 0.057 (different 1784 vs 1005 real: maiden_middle
0.8 moves every changed woman's maiden name into the middle), and
concentration/last_name 0.060 -> 0.073. A marrying daughter needs a
spouse in her new household and a lower registry maiden_middle (real
changed women keep their middle 57%). Next candidates: maiden_middle
retuned alone, surname spelling corrections between snapshots (real
close 0.25% of pairs, O'NEAL/ONEAL, VAN SCOTT/VANSCOTT), surname
concentration.

## 2026-12-01: registry phone is as of the last registration update

Real dev pairs at the same street keep their phone: both present and
different 7.4%, one missing 10.3%, while movers differ 18.0% and one
missing 30.5% (both-present pairs differ 18.6% at the same street vs 59%
for movers). Generated pairs barely depended on moves (same street differ
9.1%, one missing 21.9%; movers 14.8%, 21.5%): the phone and its missing
draw were taken anew per record. A registry keeps the phone given at
registration until the voter updates it. Added a source `reregister`
rate: in a snapshot source the phone number and its per-record missing
draw come from the last registration update (a move, or a yearly update
at `reregister`). Freezing alone made pairs agree too often (exact 4821
vs 3477 real), as the old per-record churn was standing in for it, so
the shared `phone_change_rate` went 0.05 -> 0.1 and the registry phone
missing/withheld went 0.26/0.43 -> 0.4/0.29. Dev realism seeds 7-12:
baseline 0.9792/0.9790/0.9783/0.9793/0.9795/0.9788 (mean 0.9790);
reregister 0.045 with old churn and refit missing 0.9764 to 0.9777;
churn 0.1, reregister 0.08 0.9797/0.9792/0.9790/0.9801/0.9800/0.9796
(mean 0.9796); reregister 0.12 mean 0.9796; reregister 0.08 without the
churn change 0.9785/0.9786/0.9796 on seeds 7-9. Kept 0.08. On seed 7
agreement/phone counts are both missing 9301 (real 8902), one 5146
(5192), exact 3305 (3477), different 2185 (2392), close 63 (37, typos
on a frozen number should carry like names). Next candidates: phone typo
carried per registration, surname concentration (0.066), birth_decade,
agreement/zip.

## 2026-12-01: apartment dwellers move often

Real dev current records carry a unit (#) 10.9% of the time, generated
24% (a hard-coded 0.25 per address), and real pairs that keep the same
apartment are rare: about 0.7% of pairs (the 2016 snapshot writes the
unit bare, 2025 with #, so they show as street close), against 10.7% of
generated pairs, since households in a unit moved at the owner rate.
Added population `unit_rate` and `unit_move_rate` (a household whose
current address has a unit moves at that rate); other profiles keep 0.25
and their move_rate. Registry and mixed: unit_rate 0.11. Dev realism
seeds 7/8/9: baseline 0.9797/0.9792/0.9790 (mean 0.9793); unit_rate
alone 0.9796/0.9796/0.9801; unit_move_rate 0.15 0.9795/0.9801/0.9803,
0.2 0.9810/0.9804/0.9811 (mean 0.9808), 0.25 0.9806/0.9804/0.9808, 0.3
0.9801/0.9797/0.9802, 0.35 0.9791/0.9796/0.9809. Kept 0.2; seeds
10/11/12 0.9809/0.9804/0.9812 vs 0.9801/0.9800/0.9796. Per-statistic
moves are mixed by seed (street exact did not fall on seed 7: 8644 vs
7556 real). Next candidates: the 2016 snapshot writes the unit without a
designator (real street close 2.3% of pairs: 1.0% house number changes
on the same street, 0.7% unit format, 0.5% street name variants), house
renumbering on the same street, surname concentration.

## 2026-12-01: dead voters stay on the rolls as removed

Real dev pairs are removed (2025 record REMOVED) by birth decade 71%
(1920s), 49% (1930s), 24% (1940s), 12% (1950s), 6.5% (1960s), 4.4%
(1970s-1980s), 5.8% (1990s): the rolls mark dead voters removed. Generated
removal was age-blind at 8% (1920s 2%, the dead just vanished from the
last snapshot). Added a snapshot source `deceased_removed` rate: a person
adult and alive at the first snapshot who dies before the last keeps a
removed record in it. Dev realism (removed/deceased_removed) seeds 7/8/9:
baseline 0.08/0 0.9810/0.9804/0.9811 (mean 0.9808); 0.08/0.5
0.9754/0.9760/0.9761; 0.03/1.0 0.9729/0.9743/0.9726; 0.03/0.5
0.9812/0.9808/0.9808; 0.03/0.4 0.9812/0.9812/0.9810; 0.04/0.3
0.9814/0.9816/0.9803; 0.02/0.6 0.9804/0.9806/0.9811; 0.02/0.5
0.9812/0.9811/0.9815 (mean 0.9813). Kept 0.02/0.5; seeds 10/11/12
0.9812/0.9809/0.9809 vs 0.9809/0.9804/0.9812. At 1.0 the age shape
matched (1920s 74%, 1950s 16%, 1980s 4%) but pairs removed 15.6% vs 11.8%
and missing/city 9% of records vs 3.9%: generated pairs are older (1930s
7% of pairs vs 5% real, 1990s 16% vs 11%), so too many die between
snapshots. At 0.02/0.5 the shape is flatter (1920s 58%, 1950s 9%, 1980s
2.8%). Next candidates: fewer generated deaths or younger pair mix, then
deceased_removed toward 1.0; surname concentration (0.065).

## 2026-12-01: wives take the husband's surname, retried (discarded)

Real dev pairs still change surname almost only for women (1990s women
28%, 1980s 22%, men at most 1.1%), while generated men changed as often
as women (1990s 10.8% both): husbands of female heads take the wife's
name. Retried after maiden_appended, compounds and the phone changes: a
female head with a male partner takes his surname at marriage (compound
at compound_surname_rate) and the children take it. On seed 7 men then
changed 0.0% to 1.0%, women 3% to 22%, surname changes 1127 vs 1055
(real 1511 per 20000 pairs). Dev realism seeds 7/8/9: baseline
0.9812/0.9811/0.9815 (mean 0.9813); new with maiden_middle 0.8
0.9798/0.9803/0.9806; 0.6 0.9801/0.9806/0.9808; 0.4
0.9804/0.9810/0.9804; 0.5 with shared_surname_rate 0.85
0.9799/0.9801/0.9807. On seed 7 surnames_at_shared_address went 0.012 ->
0.028 (all different 7604 -> 8061 vs 7047 real) and concentration/
last_name 0.065 -> 0.069; agreement/last_name and middle_name improved
only slightly. The sex fix still does not pay on its own: the loss comes
from households, where a wife with a compound or a not-yet-married head
now differs from her husband and children. Next candidates: surname
spelling corrections between snapshots (real close 50 vs 4), surname
concentration, birth_decade (1990s 7517 vs 5727 real).

## 2026-12-01: grown children who left are not in the household (discarded)

Generated addresses with 5+ residents are 3.2% vs 1.7% real, and 3
residents 9.8% vs 11.8%: children never leave. The discarded leave_rate
moved leavers to one-person addresses; this time a child who has left by
the end year (a yearly hazard from 18) is simply not generated, since
independent heads already stand for adults living on their own. Dev
realism seeds 7/8/9: baseline 0.9812/0.9811/0.9815 (mean 0.9813); 0.1
0.9715/0.9715/0.9709; 0.04 0.9750/0.9745/0.9749; 0.02
0.9777/0.9773/0.9775. At 0.02 on seed 7 5+ fell 1349 -> 681 (real 668)
but 3 fell too (4168 -> 3635, real 4594) and 1 rose 19426 -> 23077
(17813): smaller households need more households to fill the size, and
heads are drawn uniformly from 22 to 115, so 1990s rose 7517 -> 8277
(5727 real) and birth_decade 0.059 -> 0.087; surnames_at_shared_address
0.012 -> 0.052 (all different 9031 vs 7047). Removing members only works
once head ages follow real householder ages (few heads under 30) and
families have fewer 0-child and 4+ cases than the geometric. Next
candidates: head age distribution, then retry leaving; surname spelling
corrections between snapshots; surname concentration.

## 2026-12-01: household heads follow householder ages (discarded)

Heads are born uniformly 22 to 115 years before the end year, while real
householders are few under 30 and past 85. Tried a per-decade density on
the head's age at the end year (shared code, all profiles). Dev realism
seeds 7/8/9: baseline uniform 0.9817/0.9809/0.9815 (mean 0.9814);
census-like 0.6 (22-29), 1.0, 1.0, 1.1, 1.1, 1.0, 0.7 (80s), 0.4 (90s),
0.2 (100+) 0.9791/0.9798/0.9794; 0.7,0.9,1,1.1,1.1,1.1,1.1,1,1
0.9806/0.9807/0.9815; 0.6,0.8,0.9,1,1.1,1.2,1.2,1,1 0.9806/0.9810/0.9809.
Seed 7 only: 0.5,0.8 then 1s 0.9814; 0.5 then 1s 0.9812; 80s 1, 90s 0.8,
100+ 0.6 0.9804. With the census shape birth_decade 0.059 -> 0.101: the
population got younger, not older (1990s 7517 -> 8603 vs 5727 real,
1930s 2918 -> 1756 vs 2297, 1980s 7734 -> 9135 vs 7465), since mass moved
from old heads, whose children are already counted, to middle-aged heads
who bring children born 1975-2005. The 1990s excess comes from children
(born 20-45 years after any head age), not young heads, so head ages
alone cannot fix it. Next candidates: fewer children per household or
children born 22-38 after the head, with grown children leaving; surname
spelling corrections between snapshots; surname concentration.

## 2026-12-01: moves down the same street (discarded)

Real dev pairs change street to a close value 444 times per 20000 vs 161
generated. Most are moves to a nearby house on the same road (519 -> 533
ROSS ST, 2579 -> 2615 FRESHWATER RD, 1.3% of real pairs vs 0.8%
generated, all coincidental common names) and moves within one apartment
complex (J1 -> A6, 0.1% vs 0.01%). Tried a SAME_STREET share of moves
that keep street, city, and zip with a number 2-60 away, or another unit
at the same number. Dev realism seeds 7/8/9: baseline 0.9812/0.9811/0.9815
(mean 0.9813). Taken before the city choice: 0.02 0.9811/0.9810/0.9810;
0.04 0.9807/0.9814/0.9810; 0.08 0.9802/0.9806/0.9804 (city exact 11241 ->
11716 vs 11113 real, zip exact 9707 -> 10402 vs 9898). Inside the
same-city branch: 0.1 0.9811/0.9812/0.9810; 0.15 0.9803/0.9808/0.9813;
0.2 0.9801/0.9807/0.9810 (zip exact 10110). Same, with the zip-keep rate
of other same-city moves lowered so 40% of them still keep the zip: 0.1
0.9812/0.9816/0.9817; 0.15 0.9813/0.9812/0.9811; 0.25
0.9807/0.9805/0.9808. Seeds 10/11/12 at 0.1 0.9807/0.9805/0.9812 vs
baseline 0.9812/0.9809/0.9809: noise. At 0.1 on seed 7 street close
161 -> 393 but agreement/street 0.021 -> 0.025, since exact street pairs
are already too many (8064 vs 7556 real): too few voters move between
snapshots, and the close gain alone is too small to show. Next
candidates: more moves between 2016 and today (street exact 40% vs 38%
real); surname spelling corrections; surname concentration.

## 2026-12-01: rare surnames are rare

concentration/last_name was the worst statistic (0.065): surnames ranked
past 1000 in the sample held 27234 of 50000 generated records vs 23965
real, yet generated had 11835 distinct surnames vs 16284 real. The 25% of
people outside the Census top 20000 was spread evenly over those 20000
names, flattening the list (top 1000 share 42% of weight). Now the top
20000 keep their reweighted counts and a `*` row draws uniformly from
ranks 20001-40000 (new rare_surnames.txt) with the reweighted weight of
ranks 20001+ of the published list (16.5%). build-names.sh now also
applies the race reweighting, which it lacked. Dev realism seeds 7/8/9:
baseline 0.9812/0.9811/0.9815 (mean 0.9813); `*` also carrying the 10%
nationally outside the published list (25% total)
0.9802/0.9804/0.9805 (rest 28133, records not in the top 20000 12394 vs
7880 real); published list only 0.9822/0.9816/0.9819 (mean 0.9819).
Kept the latter: people outside the list are mostly compounds, which
marriage already builds, or Hispanic and Asian names, rare among NC
voters. Seeds 10/11/12 0.9825/0.9818/0.9820 vs 0.9812/0.9809/0.9809. On
seed 7 rest 27234 -> 26165, top 1 473 -> 540 (579 real), distinct 12877.
Generated still has few singletons (5366 vs 11335 real): rare names
repeat within households and across both snapshots, and real has more
one-off spellings. Next candidates: birth_decade (1990s), surname
spelling corrections between snapshots, sex ratio.

## 2026-12-01: middle initials completed by the last snapshot (discarded)

Real dev 2016 records have a one-letter middle name 14.9% of the time vs
4.3% for current records, and pairs switch between initial and full
middle 5.8% of the time vs 2.6% generated, almost always initial in 2016
and full today (5755 of 6605). Movers keep a 2016 initial 21% of the time,
stayers 64%. Generated draws the initial once per person and source, so
both snapshots agree. Tried a source `middle_completed` rate, drawn per
person, that replaces the initial by the full middle at snapshots after
the first. Dev realism seeds 7/8/9: baseline initial 0.10
0.9822/0.9816/0.9819 (mean 0.9819); initial/completed 0.14/0.6
0.9809/0.9811/0.9815; 0.14/0.5 0.9815/0.9814/0.9812; 0.16/0.65
0.9806/0.9805/0.9810; 0.12/0.5 0.9813/0.9813/0.9815; 0.12/0.25
0.9824/0.9817/0.9819; 0.14/0.3 0.9820/0.9818/0.9826 (0.9821); 0.14/0.2
0.9820/0.9819/0.9819; 0.15/0.3 0.9819/0.9820/0.9824; 0.13/0.3
0.9820/0.9817/0.9823. Seeds 10/11/12 at 0.14/0.3 0.9828/0.9817/0.9822 vs
baseline 0.9825/0.9818/0.9820: noise. Completing only when the
registration was updated after 2016 (move or reregister): 0.14/0.5
0.9817/0.9816/0.9820, 0.14/0.8 0.9803/0.9804/0.9809. At 0.14/0.6 on seed 7
middle close 797 -> 1644 (1400 real) while one-letter records fell
4861 -> 4226 (5370 real): pair stats want fewer completions and record
stats want more 2016 initials, because the generated sample is mostly
current records (real is 2016-heavy), so a 2016-only trait barely reaches
the record statistics. This needs the snapshot mix fixed first. Next
candidates: snapshot presence (2016-only vs current-only voters), surname
spelling corrections between snapshots, sex ratio.

## 2026-12-01: unpartnered heads are mostly women

Real dev voters are 50.8% F, 44.8% M (53% female among known sex);
generated 47.5% F, 48.0% M, so sex was 0.032. Every head was either sex
at even odds, but ACS householders with no spouse or partner are about
60% women: single parents are mostly mothers and the old who live alone
are mostly widows. This keeps every person, unlike dropping men (men
register less, discarded), so household sizes are untouched. New shared
`single_head_female_rate` for heads of households without a partner. Dev
realism seeds 7/8/9: baseline 0.9822/0.9816/0.9819 (mean 0.9819); 0.6
0.9821/0.9822/0.9829; 0.65 0.9827/0.9822/0.9824 (0.9824); 0.7
0.9833/0.9826/0.9826. Seeds 10/11/12 baseline 0.9825/0.9818/0.9820, 0.65
0.9831/0.9830/0.9822, 0.7 0.9834/0.9829/0.9828. Kept 0.65: 0.7 scores
higher but is beyond the Census share, and the rest of the gap is
registration, not households. On seed 7 sex 0.032 -> 0.010 (49.7% F,
45.8% M), birth_decade 0.059 -> 0.065. Next candidates: surname spelling
corrections between snapshots (real close 0.25% of pairs vs 0.02%),
birth_decade (1990s 15% vs 11.5% real), residents_per_address 5+ (3.4% vs
1.7% real).

## 2026-12-01: the registry rekeys names and birth dates

Real dev pairs differ by a spelling in first name 0.7% (139 per 20000)
and last name 0.25% (50), and in birth year by 2+ years 28 times;
generated 45, 2, and 0, since registry typos were carried unchanged to
both snapshots. Real spelling fixes go both ways (SCHNIDT/SCHMIDT,
SMYRE/SMVRE) and happen as often for voters who kept their street (2.95
per 1000 for last name) as for movers (3.06), so they are not
re-registrations at a new address but records re-entered or corrected,
for example on a DMV match. New source `rekeyed` rate, drawn once per
person and source: the last snapshot's first name, last name, and birth
date draw fresh typos. Dev realism seeds 7/8/9: baseline
0.9827/0.9822/0.9824 (mean 0.9824); 0.1 0.9828/0.9823/0.9826; 0.2
0.9829/0.9824/0.9827 (0.9827); 0.3 0.9829/0.9824/0.9826; 0.5
0.9828/0.9823/0.9825. Seeds 10/11/12 baseline 0.9831/0.9830/0.9822, 0.2
0.9833/0.9832/0.9824. Kept 0.2: on seed 7 first name close 45 -> 116,
last name close 2 -> 66, birth year different 0 -> 34 (close 6 vs 75
real, which is mostly the 2016 age-derived year). Next candidates:
birth_decade (1990s 7691 vs 5727 real), residents_per_address 5+ (1343 vs
668 real), removed voters young and old (one missing 8.0% vs 10.3% real,
1980s-1990s 2.5% vs 5% real).

## 2026-12-01: moves to another town stay near

Real dev pairs that change town keep the 3-digit zip prefix 34% of the
time (9998 of 29568 in-state moves out of town, 20% of all moves), and
never cross a state line. Generated kept it 21% (city/pfx 14% of moves,
state 8%): an out-of-town move picked a town under the same prefix only
half the time. Real moves are mostly short (most stay in the county), so
a move to another town now goes to one sharing the prefix 70% of the
time (shared code, NEARBY 0.5 -> 0.7). Dev realism seeds 7/8/9: baseline
0.9829/0.9824/0.9827 (mean 0.9827); 0.6 0.9839/0.9837/0.9835; 0.65
0.9847/0.9837/0.9842; 0.7 0.9842/0.9843/0.9839 (0.9841); 0.75
0.9844/0.9840/0.9843; 0.8 0.9833/0.9834/0.9840. Seeds 10/11/12 baseline
0.9833/0.9832/0.9824, 0.7 0.9847/0.9839/0.9839. Kept 0.7, where city/pfx
is 20% of moves as in real. On seed 7 agreement/zip 0.047 -> off the top
(close 2974 -> 3498, different 5646 -> 4998 vs 3337/4702 real), state
close 790 -> 542. Also tried, discarded: staying in the city 0.5 or 0.6
(0.9819 and 0.9806 mean; city different falls below real) and in-town
zip keep 0.55 (0.9828, noise). Next candidates: birth_decade (1990s),
residents_per_address 5+, removed voters (one missing 7.8% vs 10.3% real).

## 2026-12-01: first names follow NC voter demographics (discarded)

Real dev first names are longer than generated from the 1970s on (7-9
letters 36-40% of 1970s-1990s births vs 33-36% generated, 10+ 2.3% vs
1.6%), and 34% of records overall vs 32%. First names were national SSA
counts, while surnames are already reweighted to the NC voter race mix
(22% Black, 2.5% Hispanic vs 13.7% and 13.9% nationally). Tried the same
reweighting for first names in build-names.sh, using Tzioumis' race
shares for 4250 first names (Harvard Dataverse doi:10.7910/DVN/YL2OXB,
CC0, mortgage applicants, corrected for that sample's own mix): factors
JOSE 0.22, MARIA 0.38, MARY 1.08, KEISHA 1.54, LATOYA 1.56, uncovered
names 1. Dev realism seeds 7/8/9: baseline 0.9842/0.9843/0.9839 (mean
0.9841); reweighted 0.9841/0.9845/0.9837 (0.9841); reweighted with each
decade's top-1000 mass held fixed 0.9842/0.9847/0.9835 (0.9841). On seed
7 7-9 letters 15835 -> 16215 (17133 real) but 10+ 605 -> 487 (746) and
rare names 8804 -> 8381 (9936): the race mix moves length little, and the
real excess of long and unique names is in names outside every list
(inventive spellings), which the uniform rare pool cannot express. Next
candidates: rare first names drawn by length or from a richer pool,
birth_decade (1990s 7606 vs 5727 real), residents_per_address 5+ (1382
vs 668 real), removed voters (state one missing 1553 vs 2062 real).

## 2026-12-01: children born with a double surname (discarded)

Real dev records carry a compound surname 1.73% of the time (generated
0.72%, all married women), and length/last_name 10+ is 5.2% vs 4.1%. Men
show the compounds people are born with: 0.33% of 1950s births, 0.51%
1960s, 0.81% 1970s, 1.28% 1980s, 2.25% 1990s, 8.5% 2000s (women and
unknown sex about the same from the 1990s on). Most are Hispanic two-part
surnames (PEREZ RAMIREZ, CONTRERAS LOPEZ) or hyphenated children
(BROWN-HICKS), joined by a space 57% of the time. A third of real male
compound pairs disagree between snapshots (a part dropped, VEGA-FIGUEROA
/VEGA, or the separator changed). Tried population `double_surname_rate`
(rate for births from 2005, times a shape of 0.04 at 1940, 0.1 at 1975,
0.15 at 1985, 0.27 at 1995, 1.0 at 2005). Applied to every birth surname
(head, partner, roommate) and to a household's children (father's name
first, then the partner's birth surname or the other parent's), dev
realism seeds 7/8/9 baseline 0.9842/0.9843/0.9839 (mean 0.9841); 0.085
0.9848/0.9842/0.9846; 0.04 0.9837/0.9838/0.9843; 0.06
0.9843/0.9837/0.9843; 0.1 0.9843/0.9840/0.9848; 0.12
0.9839/0.9840/0.9840. But seeds 10-16 at 0.085 0.9844/0.9837/0.9838/
0.9829/0.9834/0.9841/0.9843 vs baseline 0.9847/0.9839/0.9839/0.9843/
0.9841/0.9838/0.9839. Children only, 0.085, seeds 7-16 mean 0.9841 vs
0.9841 baseline (one RNG layout gave 0.9843, which was noise). On seed 7
(children only) length/last_name 10+ 2073 -> 2266 (2556 real) and
compounds 1.29%, but surnames_at_shared_address all different 7578 ->
7787 (7047 real): a child with a double surname differs from both parents,
and generated addresses already have too many different surnames.
concentration/last_name did not move, since the rest bucket was already
too large. Next candidates: the registry dropping one part of a compound
surname (agreement/last_name different 876 vs 1511 real), then retry
double surnames; birth_decade (1990s 7606 vs 5727 real),
residents_per_address 5+ (1382 vs 668 real).

## 2026-12-01: the 2016 snapshot records age, not birth date

Real dev pairs differ in birth year by one 75 times per 20000 vs 6
generated. Almost all are the current year one above the 2016 year (474
of 109432 pairs, 0.43%), at 0.26-0.38% for births from 1950 on and rising
for older voters (0.58% 1940s, 0.89% 1930s, 1.6% 1920s). The 2016 extract
carries age, read back as the year before the snapshot minus age, so the
age is as of the next New Year and only voters born on January 1 come out
a year older; the rise with age fits registrars recording unknown birth
dates as January 1. New source `aged_snapshots`: every snapshot but the
last reports the year read back that way. Dev realism seeds 7/8/9:
baseline 0.9842/0.9843/0.9839 (mean 0.9841); new 0.9843/0.9844/0.9839
(0.9842). Seeds 10/11/12 0.9847/0.9839/0.9839 -> 0.9848/0.9840/0.9840.
Draws no randomness, so the gain is not noise. On seed 7 birth year close
6 -> 67 (75 real). Next candidates: January 1 placeholder birth dates for
older registrants, the registry dropping one part of a compound surname
(last name different 876 vs 1511 real), birth_decade (1990s 7606 vs 5727
real), residents_per_address 5+ (1382 vs 668 real).

## 2026-12-01: purged legacy registrations carry a placeholder birth date

Real dev records have birth year 1899 2833 times (0.53%, 260 vs 0 in the
birth_decade sample), all in the 2016 snapshot: 2765 of 149897 voters seen
only in 2016 (1.8%), against 61 of 109432 still registered today (0.06%).
That is age 116, the 2016 age read back from a 1900-01-01 placeholder for
registrations without a birth date; 97% of them also lack a phone, and the
linked ones were born 1900-1950. New source rate `undated`: per person,
a voter absent from the last snapshot (dead, not kept as removed) gets
1900-01-01 in earlier snapshots. Dev realism seeds 7-12: baseline
0.9843/0.9844/0.9839/0.9848/0.9840/0.9840 (mean 0.98423); 0.02 no
change; 0.08 and 0.11 0.9844/0.9845/0.9840 on 7-9; 0.1
0.9844/0.9845/0.9840/0.9849/0.9841/0.9841 (mean 0.98433). On seed 7
1890s 0 -> about 270 (260 real). Generated snapshot-only voters are only
the dead, so the rate is higher than real's 1.8%. Next candidates: very
old deadwood lingering (1900s 48 vs 141 real), the registry dropping one
part of a compound surname (last name different 876 vs 1511 real),
birth_decade 1990s (7606 vs 5727 real), residents_per_address 5+ (1382 vs
668 real).

## 2026-12-01: husbands do not take the wife's surname (discarded)

Real dev pairs change last name for 11.0% of women and 0.58% of men (men
mostly punctuation, O'BRIEN/OBRIEN, or a dropped compound part); women's
rate rises from 0.6% (1920s births) to 29% (1990s). Generated: women 4.7%,
men 5.5%. A partner takes the head's surname and a partnered head's sex is
random, so half of opposite-sex couples have the husband take the wife's
name (BRIAN CARR -> MELVIN with CARR as middle). Tried: an opposite-sex
partnered head is always the man (same-sex couples unchanged). Seed 7 men
0.7%, women 8.6%, but agreement/last_name different 876 -> 799 (1511 real),
surnames_at_shared_address 0.008 -> 0.026 (all different 7578 -> 7948 vs
7047 real), middle name and street agreement worse. Dev realism seeds 7-12
baseline 0.9844/0.9845/0.9840/0.9849/0.9841/0.9841 (mean 0.98433); new
0.9840/0.9850/0.9841/0.9839/0.9843/0.9831 (0.98407); with
shared_surname_rate 0.7 -> 0.85 0.9838/0.9837/0.9835/0.9838/0.9838/0.9832
(0.98363). The sex split is right but the other statistics were tuned
around the wrong one. Next candidates: find why shared-address surnames
diverge when women hold the married name (children, roommates), then
retry; the registry dropping one part of a compound surname; birth_decade
1990s (7605 vs 5727 real); residents_per_address 5+ (1382 vs 668 real).

## 2026-12-01: legacy registrations carry only the middle initial

Real dev 2016 records have a one-letter middle name 16% of the time,
current ones 4.7%, and both fall with age: 2016 27% (1930s births), 22%
(1940s), 19% (1950s), 17% (1960s), 12% (1970s), 4% (1980s), 1.8%
(1990s); current 15%, 10%, 8.4%, 5.7%, 3.1%, 2.1%, 1.8%. So 4.0% of real
pairs have the full middle now and the initial in 2016 (0.6% the
reverse), 6.3% of movers and 4.2% of stayers: old records were completed
later, not only on re-registration. Generated used a flat 10% per person,
so middle close was 939 vs 1400 real per 20000 pairs. New source rates
`legacy_initial` (per person, times a birth-year shape from 1.44 at 1915
to 0 at 1995) and `initial_completed` (per person, full middle in the
last snapshot); registry middle_initial 0.10 -> 0.04. Dev realism seeds
7/8/9 baseline 0.9844/0.9845/0.9840 (mean 0.98430); middle_initial/
legacy/completed 0/0.25/0.6 0.98327 (too few initials, 4178 vs 5370
real); 0.01/0.25/0.6 0.98347; 0/0.25/0.5 0.98373; 0.03/0.25/0.4
0.98450; 0.05/0.25/0.3 0.98450; 0.02/0.35/0.4 0.98413; 0.05/0.15/0.5
0.98437; 0.04/0.3/0.3 0.98420; 0.04/0.25/0.35 0.9845/0.9847/0.9843
(0.98450); noise initial 0.01 and 0.005 slightly worse. Kept
0.04/0.25/0.35; seeds 10/11/12 0.9849/0.9841/0.9841 -> 0.9848/0.9841/
0.9843 (seeds 7-12 mean 0.98433 -> 0.98445). The draws use keyed RNGs,
so other statistics are unchanged. On seed 10 middle close 1355 (1400
real), one-letter middles 5988 (5370 real). Next candidates: the
registry dropping one part of a compound surname (last name different
876 vs 1511 real), birth_decade 1990s (7605 vs 5727 real),
residents_per_address 5+ (1382 vs 668 real).

## 2026-12-01: voters moving out of state are cancelled (discarded)

Real dev records are all in NC (513171 NC, 2 other, the rest blank), and
pairs never disagree on state: 17938 exact, 2062 one missing (removed).
Generated pairs have 539 close (two-letter codes differ) from moves across
a state line, which a state registry never records: the voter registers
in the new state and NC cancels the old registration. Tried a source rate
`moved_away`: a voter whose last-snapshot address is in a different state
than the first snapshot's is removed in the last snapshot, the rest kept
as deadwood at their last in-state address. Dev realism seeds 7/8/9
baseline 0.9845/0.9847/0.9843 (mean 0.98450); moved_away/removed
0.8/0.02 0.98353; 0.0/0.02 (all deadwood) 0.98300; without the deadwood
branch (rest keep the new address) 1.0/0.02 0.98293, 1.0/0.01 0.98367,
1.0/0.0 0.98373, 0.9/0.01 0.98413. Agreement/state then matches
(one missing 1914-2036, distance 0.027 -> 0.001-0.007), but the
cross-state pairs were padding city/street/zip "different": with them
removed city exact 11555 vs 11113 real, street exact 8264 vs 7556, and
removed singletons push missing/city per record 2549 -> 3087 (1947 real).
Stale in-state addresses are worse still (city distance 0.050). Real
pairs change address more often within the state than generated ones do,
so cross-state moves stand in for missing in-state moves. Next
candidates: raise in-state moves first (move_rate, SAME_STATE share),
then retry cancellation; the registry dropping one part of a compound
surname (last name different 859 vs 1511 real); birth_decade 1990s (7559
vs 5727 real); residents_per_address 5+ (1358 vs 668 real).

## 2026-12-01: voters who go by their middle name register with a first initial

Real dev records have a one-letter first name 670 times in 534085 (61 vs
4 generated in the length/first_name sample): J MARK PAGE, B ASHLEY
ANDERSON, S T KIMBROUGH. They are mostly people going by the middle name,
and the rate falls steeply with age: of linked pairs 0.8% for 1920s births,
0.26% 1930s, 0.17% 1940s, 0.065% 1950s, 0.043% 1960s, 0.026% 1970s,
0.012% 1980s, about halving every ten years. It persists: 53 pairs have
the initial in both snapshots, 23 only in 2016 (full name now, about the
30% completion of legacy middle initials), 6 only now. 2016-only voters
have it 0.27% of the time, as they are mostly old deadwood. New source
rate `first_initial`, per person, times 2^((1945 - birth year) / 10),
reusing the `initial_completed` draw for the last snapshot; the noise
draws are kept so no other statistic moves. Dev realism seeds 7-12 at 0
0.98446/0.98472/0.98427/0.98484/0.98408/0.98433 (mean 0.98445); 0.002
mean 0.98449; 0.003 0.98452/0.98478/0.98433/0.98489/0.98412/0.98438
(0.98450); 0.004 0.98450. Kept 0.003. Only concentration/first_name,
length/first_name, and agreement/first_name changed, all closer. Next
candidates: long first names (10+ letters 528 vs 746 real, a thin tail
of rare long names such as MARGUERITE, CLEMENTINE), the registry
dropping one part of a compound surname (last name different 859 vs
1511 real), birth_decade 1990s (7559 vs 5727 real), residents_per_address
5+ (1358 vs 668 real).

## 2026-12-01: children per household are Poisson

Generated addresses with 5+ residents were 1358 vs 668 real per sample,
3 residents 3988 vs 4594: the geometric child count (mean 1) puts half of
households at no children and 6% at four or more, while completed
families cluster at one to three. The earlier "adult children leave"
attempts named this as the prerequisite. Children are now Poisson.
Dev realism seeds 7-12 baseline 0.98452/0.98478/0.98433/0.98489/0.98412/
0.98438 (mean 0.98450); Poisson mean 1.0 0.98469/0.98424/0.98444/0.98422/
0.98529/0.98447 (0.98456; 3 overshoots, 5277); 0.9 0.98489/0.98541/
0.98500/0.98470/0.98495/0.98491 (0.98498, above baseline on every seed);
0.8 mean 0.98407; 1.1 mean 0.98407. Kept 0.9 in registry and mixed. On
seed 7 residents_per_address 1/2/3/4/5+ 20557/17218/5000/1469/470 (real
17813/14277/4594/1568/668). The change reshuffles the RNG, so other
statistics moved by noise. Next candidates: too many one- and
two-resident addresses (heads drawn uniformly from 22 to 115), the
registry dropping one part of a compound surname (last name different
859 vs 1511 real), birth_decade 1990s (7559 vs 5727 real), real moves
within the state (street close 444 vs 160 real, mostly renumbering or
nearby houses on the same road; move_rate 0.11/0.12 alone scored
0.98341/0.98164 on seeds 7-9, city and zip exact fell too far).

## 2026-12-01: a missing middle name persists in the registry

Real dev pairs have a middle name in both snapshots 92.8%, in neither
4.7%, in one only 2.5% (1.3% each way): a voter with no middle name on
file mostly has none in either snapshot. Generated had one missing 806
vs 573 real per 20000 pairs, as the registry dropped the middle from 2%
of records independently. The registry's middle_name missing rate is now
0.0125. Dev realism seeds 7-12 baseline 0.98489/0.98541/0.98500/0.98470/
0.98495/0.98491 (mean 0.98497); 0.0125 0.98511/0.98525/0.98492/0.98550/
0.98510/0.98522 (0.98518); 0.0075 mean 0.98488, 0.01 0.98506, 0.015
0.98502 (the skipped noise draws reshuffle the RNG, about 0.0003 of
noise). agreement/middle_name fell on every seed (0.0293 -> 0.0156 mean)
while missing/middle_name rose (0.0014 -> 0.0074). Also tried persistent
absence: middle_name_rate 0.953/0.95/0.955 with missing 0.0125/0.01/0.015
(0.98481/0.98479/0.98475), and registry withheld middle 0.01/0.02 (0.98479/
0.98427): both missing is already above real (1117 vs 991 on seed 7), so
only the random part was too high. Noted while looking: generated
snapshots split 40% 2016 / 60% current (real 58/42), and real current
records rise toward young cohorts (1990s and 2000s above the 1960s) while
older cohorts are 0.6 as many as in 2016. Next candidates: real women
changing surname at divorce or remarriage (6.4% of pairs, GRAY -> RIDDLE,
some reverting to the 2016 middle name), the registry dropping one part
of a compound surname (193 shrank, 577 grew per 125980 pairs),
birth_decade 1990s.

## 2026-12-01: newlyweds move into a new home (discarded)

Real dev pairs that change surname almost always change street too: of
6704 women with a different last name, 6638 moved (99%). Generated
surname changes kept the street 30% of the time (172 of 565 women on seed
7), since the partner is in the household from the start and the
marriage does not move it. Real women change surname by birth decade
0.6% (1920s), 2.8% (1950s), 7.4% (1960s), 12% (1970s), 21% (1980s), 27%
(1990s), men 0.2% to 0.7%; 397 women in 2016 had as middle name the
surname they carry now (divorce reverting to the maiden name). Tried:
the household moves in the partner's marriage year. Dev realism seeds
7-12 baseline 0.98511/0.98525/0.98492/0.98550/0.98510/0.98522 (mean
0.98518); with move_rate 0.1 0.98404/0.98379/0.98309/0.98330/0.98281/
0.98349 (0.98342: street exact 7925 -> 7364 vs 7556 real, city and zip
worse); move_rate 0.09 0.98500/0.98485/0.98529/0.98521/0.98521/0.98568
(0.98521, noise: street better 0.018 -> 0.016, zip and middle name
worse); 0.08 mean 0.98369. Noticed: generated partners marry uniformly
from 20 to the end year, so women born in the 1920s-1940s change surname
between snapshots 2-3% of the time (real under 1.4%) and 1990s women only
10% (real 27%). Next candidates: marriage at realistic ages (most in the
twenties and early thirties), then retry the wedding move; divorce with
reversion to the maiden name; the registry dropping one part of a
compound surname; birth_decade 1990s (7673 vs 5727 real).

## 2026-12-01: marriage at realistic ages (discarded)

The last entry found partners marrying uniformly from 20 to the end year.
Tried: the marriage age is 18 plus a gamma(2) wait whose mean rises with
the birth cohort (21 for 1950, 0.2 a year, clamped 20.5 to 29); a wedding
after the end year leaves the birth surname. Dev realism seeds 7-12
baseline mean 0.98518; marriage ages 0.9837/0.9840/0.9845/0.9835/0.9835/
0.9834 (mean 0.9838). agreement/last_name rose from 0.031 to 0.062 on
seed 7: pairs with a different last name fell from 1216 (5.4%) to 412
(1.8%) per 22600 pairs, real 1511 per 20000 (7.6%). Women changing
surname between snapshots by decade, base vs tried: 1960s 3.4% vs 0.2%,
1970s 4.1% vs 0.5%, 1980s 6.5% vs 3.0%, 1990s 11% vs 6.5% (real 7.4%,
12%, 21%, 27%). The uniform year was hiding the gap: only a head's
partner ever marries, so the young women who make up most real changes
(daughters, and anyone single at the start) never do, and nobody
divorces or remarries. Next candidates: adult children marry and change
surname (daughters born before the end year minus 20), then realistic
marriage ages; divorce with reversion to the maiden name for women in
their 40s-60s; the registry dropping one part of a compound surname;
birth_decade 1990s.

## 2026-12-01: daughters marry and move out (discarded)

The last entry found that only a head's partner ever changes surname.
Tried: each daughter (daughter_marriage_rate 0.7) marries at 19 plus a
gamma(2, 3.5) wait, takes a new surname (compound at
compound_surname_rate), and moves at the wedding to her own address near
the parents', which then moves at move_rate. Dev realism seeds 7-12
baseline mean 0.98518; daughter alone 0.9806/0.9805/0.9814/0.9819/0.9809/
0.9811 (mean 0.9811); with a husband joining her new home (born -1 to +4
years from her, his own address before the wedding) 0.9801/0.9801/0.9803/
0.9798/0.9794/0.9803 (mean 0.9800). On seed 7, agreement/last_name improved
(different 882 -> 1233, real 1511) but residents_per_address got worse:
1/2/3/4/5+ base 20387/17386/4939/1527/447, alone 28106/16759/4094/902/220,
with husband 22383/20644/3612/794/200 (real 17813/14277/4594/1568/668).
Taking daughters out empties the large households that are already too
rare, and only daughters leave, so the husbands skew sex. Middle names
also got worse (different 1137 -> 1852, real 1005): the registry puts the
maiden name in the middle of 80% of married records, drawn per record. In
real dev pairs, of women whose surname changed between snapshots, 4996
kept the same middle, 1960 got the old surname as middle, 437 had the new
surname as the old middle (reversion), 284 lost a middle, and 1208 had a
different middle. So a name change between snapshots keeps the middle
about 60% of the time, but generated changes keep it 20%. Next candidates:
the maiden middle as a per-person choice that a registry update rarely
adds (this blocks any surname change between snapshots); households that
grow (couples having children after the start year) before children can
leave; then children of both sexes leaving home, with daughters marrying.

## 2026-12-01: the maiden middle name changes only with a new registration

Generated pairs with the same last name in both snapshots had a different
full middle name 3.7% of the time for women and 4.1% for men (real 4.6%
and 1.5%): `maiden_middle` was drawn per record, so anyone married before
2016 flipped between the given middle and the birth surname (DANIEL PRICE
LITTLEJOHN / ALLEN), which real men almost never do. Real women do flip
(CORBETT LYNCH / ELIZABETH), since the middle name comes from whichever
registration form is on file. The draw is now kept per person and
registration (the same registration year that sets the phone). A pure
per-person draw scored 0.98508/0.98455/0.98511/0.98494/0.98488/0.98519
(mean 0.98496): women's stable-surname flips fell to 1.4% (real 4.6%).
Dev realism seeds 7-12 baseline 0.98511/0.98525/0.98492/0.98550/0.98510/
0.98522 (mean 0.98518); per registration 0.98574/0.98551/0.98511/0.98552/
0.98523/0.98534 (0.98541, above baseline on every seed); with
maiden_middle 0.7 mean 0.98504, 0.9 mean 0.98539. Kept 0.8. On seed 7
stable-surname flips are now women 3.1%, men 3.6%: the remaining male
flips are husbands who took the wife's surname, the known sex problem.
Next candidates: the registry dropping one part of a compound surname;
divorce with reversion to the maiden name; birth_decade 1990s; long
first names (10+ letters 594 vs 746 real).

## 2026-12-01: double first names (discarded)

Real dev records carry a two-word first name 0.38% of the time (women
0.49%, men 0.21%, flat by birth decade near 0.36% and 0.5% to 0.6% from
the 1990s): MARY ANN, JO ANN, ANN MARIE, MARY BETH. A third of them have
no middle name (8% overall), so the second word is often the given middle.
Of real pairs with a two-word first name, 49% agree, 10% differ only in
the separator, and 41% differ (VICKI ANN/ANN vs VICKI/ANN, MARY ELIZABETH/
STEWART vs MARY/ELIZABETH). Generated never. Tried first a registry
`middle_in_first` rate drawn per person and registration, which writes
the middle into the first name field: seeds 7-12 baseline mean 0.98541;
0.003 mean 0.98532, 0.005 0.98526, 0.008 0.98507. At 0.008 on seed 7
agreement/first_name different went 119 -> 358 (real 132): registration
changes between snapshots flip it far more often than real. Then a
population `double_first_rate` (men at 0.4 times), drawn per person: 35%
of them move a one-word middle into the first name, the rest add a filler
middle name. 0.005 0.98510/0.98559/0.98497/0.98573/0.98507/0.98531 (mean
0.98530, two-word first names 0.36% of records, the real share); 0.0075
0.98522; 0.01 0.98565; 0.015 0.98550; 0.02 0.98567. Not monotone, and
only rates at twice the real share score above baseline. At 0.005 on seed
7 length/first_name 10+ 541 -> 622 (real 746) but the rare-name bucket
stayed at 8854 vs 9936 real: joined names like LISA MARIE canonicalize to
new rare strings, yet the gap is mostly inventive single-word spellings.
Next candidates: rare first names drawn by length or spelling variants of
common names; the registry dropping one part of a compound surname (real
women 220 compound -> part vs 653 part -> compound between snapshots,
generated never); divorce with reversion to the maiden name.

## 2026-12-01: the 2016 snapshot writes units without a designator

Real dev pairs differ in street by a close value 2.2% of the time, by
category per 10000 pairs: house number 120, unit format 75, apostrophe or
spacing 15, directional 15, spelling 10, street type 8. Generated: house
number 32, typo spelling 64, unit format never. NC's 2016 extract writes a
unit bare (323 W TROLLINGER AVE C3: 388 of 310000 2016 records have APT,
36 a #) and the current file with # (11.8% of records), so a voter in the
same apartment shows a different street string. Added a source rate
`bare_unit`: snapshot records before the last write the unit with no
designator; the registry uses 1.0 (no RNG draw, so other draws are
unchanged). Dev realism seeds 7-12 baseline 0.98574/0.98551/0.98511/
0.98552/0.98523/0.98534 (mean 0.98541); new 0.98594/0.98574/0.98525/
0.98574/0.98541/0.98553 (mean 0.98560), above baseline on every seed. On
seed 7 agreement/street 0.0184 -> 0.0129 (exact 7925 -> 7802 vs 7556
real), but close stayed 186 (444 real): generated street names are short
(4660 OAK ST), so the added word "unit" is more than a fifth of the
string and counts as different, while real NC road names are long. Next
candidates: longer, rural street names (MOORE'S CHAPEL CEMETARY RD) with
apostrophes the 2016 extract drops; directional prefixes dropped between
snapshots; the registry dropping one part of a compound surname (real men
with a compound current surname had a single part in 2016 27% of the
time, generated men never carry compounds).

## 2026-12-01: the registry writes one part of a compound surname (discarded)

Real dev pairs switch between a compound surname and one of its parts 56
times per 10000 pairs (generated 29) and keep the same compound 80 times
(generated 60). Old compound, new part: women 63 kept the first part, 70
the second, men 22; old part, new compound: women 249 first (a marriage
after 2016), 135 second (an already married woman adding her birth
surname), men 60. So a registration form often carries only one part,
either one. Tried a registry rate `compound_part`, drawn per person and
registration (as maiden_middle), writing the first or second part at even
odds. Dev realism seeds 7-12 baseline 0.98594/0.98574/0.98525/0.98574/
0.98541/0.98553 (mean 0.98560); 0.12 mean 0.98561; 0.25 0.98598/0.98570/
0.98521/0.98575/0.98538/0.98557 (0.98560); 0.4 0.98555. At 0.25 on seed 7
compound/part switches 29 -> 46 (real 56), agreement/last_name 0.0325 ->
0.0307, but same compound 60 -> 32 (real 80), compound share of records
0.80% -> 0.60% (real 1.92%) and length/last_name 0.0135 -> 0.0155. With
compound_surname_rate 0.2 to make up the share: without dropping 0.98527,
with 0.25 0.98544, both below baseline. Generated compounds are too few
and all married women, so dropping parts mostly spends the ones there
are. Next candidates: compounds people carry from birth and keep (real
men hold 16% of compound records, generated none), then retry; longer
rural street names with apostrophes the 2016 extract drops; directional
prefixes dropped between snapshots.

## 2026-12-01: divorced single mothers revert to the maiden name (discarded)

Real dev pairs by sex, surname change from the 2016 record to the current
one: women 3.2% marry with the old surname now the middle, 0.7% revert
(the new surname was the 2016 middle, CAROL ACTON DIXON -> CAROL DIXON),
1.1% compound, 8.2% other; men 0.6% in all. Generated single heads never
carry a married surname, so no one reverts. Tried population rates
`formerly_married_rate` (an unpartnered female head has a birth surname
and took the household surname 20 to 35 years after birth) and
`reversion_rate` (yearly hazard after that marriage of returning to the
birth surname), set in every profile. Dev realism seeds 7-12 baseline mean
0.98560 (0.0/0.0, with the extra draws only, 0.98546); 0.5/0.02 0.98486;
0.5/0.0 0.98520; 0.2/0.02 0.98532; 0.1/0.03 0.98538; 0.3/0.01 0.98554;
0.2/0.0 0.98536. At 0.5/0.02 on seed 7 agreement/last_name 0.033 -> 0.020
(different 861 -> 1121 vs 1511 real), but agreement/middle_name 0.010 ->
0.020 (different 982 -> 1246 vs 1005): the new married women draw a maiden
middle per registration and flip between it and the given middle, and
surnames_at_shared_address all different rose 8026 -> 8289 (7047 real).
Even with no reversion, the formerly married women alone cost realism, so
the middle-name flips, not reversion, drive the loss. Next candidates: the
sex problem first (generated men change surname 4.6% of pairs vs 0.6%
real, with a maiden middle 374 times vs 9 real per 114000), then retry;
compounds carried from birth; directional prefixes dropped between
snapshots.

## 2026-12-01: the wife takes the husband's surname when she heads the household (discarded)

A partnered household's partner took the head's surname whatever the
sexes, so when a woman heads an opposite-sex couple her husband changes
his name. Generated men change surname between snapshots 4.7% of pairs,
women 4.8% (real men 0.6%, women 13%). Tried making the woman the one who
changes in that case: she gets a birth surname and marries into the
household surname (compound at compound_surname_rate). On seed 7 men
0.047 -> 0.009, women 0.048 -> 0.086. Dev realism seeds 7-12 baseline
0.98594/0.98574/0.98525/0.98574/0.98541/0.98553 (mean 0.98560); with
compound_surname_rate 0.12 mean 0.98494; 0.06 (the old effective compound
count) 0.98510/0.98510/0.98534/0.98545/0.98555/0.98525 (0.98530); 0.09
0.98532. At 0.12 surnames_at_shared_address 0.0044 -> 0.0202: female
heads now get compounds, which split one-surname households (real
households are 53% one surname, and generated already match). At 0.06
the loss is mostly length/middle_name 0.0269 -> 0.0293 (maiden middles
move from men to women, 4-6 letters 53.4% -> 54.5% vs 52.5% real) and
concentration/last_name. The fix is right for surname change by sex but
other stats were tuned around the old behavior. Next candidates: retry
with a maiden middle length check (real married women's middles vs
generated); compounds carried from birth and kept; directional prefixes
dropped between snapshots.

## 2026-12-01: streets carry directionals the registry restandardizes

Real dev streets carry a directional on 10.9% of numbered addresses (6.9%
a prefix, N MAPLE ST; 4.0% a suffix, often a quadrant, QUINN DR NW);
generated streets had none. Among real pairs at the same number and
street with a directional, 4.5% differ between 2016 and today (125
dropped, 74 added, 31 changed or moved: 3205 QUINN DR NW -> 3205 QUINN
DR), all counted as close streets. Added a population
`directional_rate` 0.103 (prefix 63%, keyed by street, kind, and city so
a street is consistent) in every profile, and a source rate
`directional_dropped`, drawn per address, omitting it in snapshots before
the last; the registry uses 0.045. Dev realism seeds 7-12 baseline
0.98594/0.98574/0.98525/0.98574/0.98541/0.98553 (mean 0.98560); after
0.98578/0.98558/0.98547/0.98550/0.98518/0.98621 (mean 0.98562). The
targeted agreement/street falls 0.0198 -> 0.0177 averaged over seeds
(seed 7 close 186 -> 211, real 444); the other moves are noise from the
longer street strings shifting typo draws. A drawing from the main rng
instead of a street key gave mean 0.98553. Remaining close-street gaps:
compound words split or joined (SILVER LEAF / SILVERLEAF, 14 per 10000
real pairs vs 1), suffix word changes (DR -> CT, 13 vs 0), and longer
rural street names.

## 2026-12-01: households move down their own road

Real dev pairs keep the street and change only the house number 1.2% of
the time (1335 of 114149; zip agrees 98%, number within 10 35%, within 50
66%; phone agrees 54%, between staying 81% and moving 40%, so mostly
short moves with some readdressing). Generated pairs did so 0.6%, nearly
all coincidental common street names with numbers over 1000 apart. Street
exact was too high (7810 vs 7556 real) and close too low (201 vs 444), so
unlike the discarded same-street share of moves, these are added moves:
a population `street_move_rate`, a yearly hazard for a household not in a
unit, keeps street, kind, directional, city, and zip and moves the number
1 to 600 on a log scale, with a new landline. Dev realism seeds 7-12
baseline 0.98578/0.98558/0.98547/0.98550/0.98518/0.98621 (mean 0.98562);
0.0 with the extra draws 0.98576; 0.001 0.98582; 0.0015 0.98549; 0.003
0.98588; 0.005 0.98572/0.98649/0.98592/0.98609/0.98601/0.98546 (mean
0.98595); 0.008 0.98589; 0.012 0.98570. Kept 0.005 in every profile.
agreement/street mean 0.0177 -> 0.0065 (seed 7 exact 7574, close 350 vs
7556/444 real); the added moves are about 1.4% of pairs, near the real
1.2%. Other moves are noise. Remaining close-street gaps: apostrophes in
road names the 2016 extract drops (MOORE'S -> MOORES, 17 per 10000 real
pairs), street type changes (DR -> CT), longer rural road names.

## 2026-12-01: voters who die between snapshots were on the first rolls

Real dev voters seen once are almost never removed when old (1920s 0.8%,
1930s-1950s 2.5%): a dead voter's removed 2025 record comes with a 2016
record. Generated one-record voters born in the 1920s were removed 29%
and 1930s 27%, since a single record always lands in the last snapshot,
so a voter who died between snapshots appeared only as a removed
registration; removed records were 5.2% vs 3.9% real while removed pairs
were 1640 vs 2062. Now a voter adult and alive at the first snapshot who
dies before the last has their first record in the first snapshot, and
the removed one (at `deceased_removed`) as the second. Dev realism seeds
7-12 baseline 0.98572/0.98649/0.98592/0.98609/0.98601/0.98546 (mean
0.98595); deceased_removed 0.5 0.98583; 0.6 0.98630; 0.65 0.98670; 0.7
0.98709/0.98758/0.98733/0.98681/0.98680/0.98648 (mean 0.98702); 0.75
0.98601; 0.8 0.98545; 1.0 0.98207; 0.7 without the code change 0.98449.
Kept 0.7. On seed 7 removed pairs 2070 (2062 real), missing/city 1866
(1947), and removal of multi-record voters by decade 1920s 66%, 1930s
47%, 1940s 24%, 1950s 11% (real 70/49/24/12). agreement/zip 0.026 ->
0.009 and city 0.021 -> 0.014. Removal of young pairs is still low (1990s
2.4% vs 5.8% real), the out-of-state movers NC removes. Next candidates:
retry removing voters who leave the state now that removal counts match;
birth_decade (1990s 7377 vs 5727 real).

## 2026-12-01: registry addresses are validated, retried after moves (discarded)

Retried the discarded validated-address idea now that moves match (seed 7
street exact 7571, close 346 vs 7556/444 real). City close is still 224
vs 10 real, all snapshot typos. Tried a source flag `validated_address`:
the registry drops the snapshot typo on city and zip, still drawing it so
the rng stream is unchanged. Dev realism seeds 7-12 baseline
0.98709/0.98758/0.98733/0.98681/0.98680/0.98648 (mean 0.98702); new
0.98653/0.98723/0.98687/0.98638/0.98632/0.98644 (mean 0.98663); skipping
the draw instead 0.98649/0.98617/0.98656/0.98654/0.98709/0.98663 (mean
0.98659). On seed 7 city close 224 -> 0 but exact 11173 -> 11397 (11113
real), so agreement/city 0.014 -> 0.015; zip exact 9774 -> 9987 (9898).
residents_per_address 0.025 -> 0.040: typos were splitting shared
addresses, and without them 1 resident fell 20154 -> 19038 while 2 rose
17653 -> 17838 (real 17813/14277). The typos still stand in for city
changes pairs lack (different 6533 vs 6815 real) and for too few
one-resident addresses. Retry after those: in-state moves across towns,
and households with fewer 2-person addresses.

## 2026-12-01: the 2016 snapshot holds no one under 18 (discarded)

The real dev 2016 snapshot has no birth year after 1997, and 1997 has
about half the 1996 count (1079 vs 2089; 1998 and 1999 zero). NC ended
preregistration in 2013, so the 2016 rolls hold only voters already 18.
Generated 2016 records ran flat through 1999 at the registry's min_age
of 17 (seed 7: 526-548 a year for 1997-1999 per 100000). Tried a source
`early_min_age`: in snapshots before the last, a person must have
reached that age by June of the snapshot year. Dev realism seeds 7-12
baseline 0.98709/0.98758/0.98733/0.98681/0.98680/0.98648 (mean 0.98702);
19 (the real cutoff) 0.98601/0.98675/0.98703/0.98704/0.98723/0.98645
(mean 0.98675); 18 mean 0.98705 (noise); 20 mean 0.98650. At 19 on seed
7 birth_decade improved (1990s 7377 -> 6850 vs 5727 real), but
agreement/street 0.005 -> 0.016, zip 0.006 -> 0.017, phone 0.020 ->
0.031, and state 0.024 -> 0.033. This is the same failure as the
discarded registration lag: taking young voters out of pairs leaves
pairs of older people, and generated moves do not depend on the
member's age, so the pairs lose movers that real young pairs have. Retry
both after moves depend on age, which needs grown children to leave the
parental household first.

## 2026-12-01: a blank sex comes with a blank middle name (discarded)

Real dev records with sex U leave the middle name blank far more often
than others: singletons 29.6% vs 8.8%, the U side of one-U pairs 11.5%
vs 5.9%, both-U pairs 14.5%. Generated U records miss it 7% like the
rest, and missing/middle_name is low (3456 vs 3928 real on seed 7).
Tried a source rate `middle_blank_with_sex`: a record whose sex is
missing or withheld drops the middle name, keyed per person and year.
Dev realism seeds 7-12 baseline 0.98709/0.98758/0.98733/0.98681/
0.98680/0.98648 (mean 0.98701); 0.1 mean 0.98698; 0.2 0.98681; 0.3
0.98648. Only on forms filed after the first snapshot (registered after
2016): 0.3 0.98706/0.98752/0.98723/0.98682/0.98677/0.98648 (0.98698),
0.5 0.98678. At 0.5 restricted, seed 7 missing/middle_name matches
(3934) but agreement/middle_name one missing 535 -> 807 (573 real): the
generated per-record sex blank lands in pairs, while in real data the
excess is mostly in current-only voters. Real U is also age dependent
(current snapshot 3% of 1940s births, 11% 1980s, 14% 1990s; generated a
flat 4%), so the missing piece is new young registrants skipping
optional fields. Retry after sex blanks depend on registration age and
recency rather than a flat per-record rate.

## 2026-12-01: children born at realistic parental ages (discarded)

Children are born uniformly 20-45 years after the head, while real
parents' ages at a birth peak in the late 20s. Tried a triangular gap
after the head's birth year (shared code), skipping a child whose year
falls after the end year instead of crowding them into the last years.
Dev realism seeds 7-12 baseline 0.98709/0.98758/0.98733/0.98681/
0.98680/0.98648 (mean 0.98702); triangular 18/27/45
0.9859/0.9859/0.9861/0.9863/0.9856/0.9858 (mean 0.98593); symmetric
20/32.5/45 0.9871/0.9870/0.9868/0.9869/0.9867/0.9859 (mean 0.98673). At
18/27/45 on seed 7 birth_decade 0.058 -> 0.072: children of old heads
moved earlier, so 1930s 3106 -> 3242 and 1940s 5103 -> 5577 (2297/4852
real) while 1950s-1970s fell (6838/7197/7290 vs 7552/8510/8321 real) and
1990s stayed 7396 (5727 real). agreement/phone 0.020 -> 0.032 and zip
0.009 -> 0.017 as well. The 1990s excess is adult children counted at
the parental address, not when they were born, so the gap alone cannot
fix it; this adds to the evidence that grown children need to leave
households before age-dependent moves and registration can be retried.

## 2026-12-01: rare first names come from the SSA tail

A first name draw landing on a decade's `*` row (the births outside the
SSA top 1000) took a name uniformly from every top-1000 name of that sex,
so the rare mass went to names that are common in some decade: seed 7
first names ranked past 1000 were 8765 vs 9936 real and 101-1000 22053 vs
20141. Real names past rank 1000 are half outside the SSA top-1000 lists
and longer (8+ letters 25% vs 13%). Now `rare_first_names.txt` holds the
full SSA yearly files' names (5+ births, mirrored in wesm/pydata-book)
outside each decade's top 1000, weighted by births, and a `*` draw
samples the decade's table. Dev realism seeds 7-12 baseline
0.98709/0.98758/0.98733/0.98681/0.98680/0.98648 (mean 0.98702); top 500
per decade and sex mean 0.98730; top 1500 0.98731; the full tail (4.3 MB)
0.98742/0.98760/0.98810/0.98809/0.98758/0.98755 (0.98772); names under
1000 births thinned to probability births/1000 at weight 1000 (400 KB)
0.98769/0.98784/0.98756/0.98752/0.98774/0.98786 (0.98770). Kept the
thinned tail. On seed 7 concentration/first_name 0.038 -> 0.020 (rest
9822 vs 9936 real) and length/first_name 0.026 -> 0.020 (10+ 455 -> 552
vs 746). The remaining long-name gap is immigrant names (MUKESHKUMAR,
XIAODONG) and two-word first names, which no birth list holds. Next
candidates: surname concentration (0.038-0.047), middle name lengths.

## 2026-12-01: young voters write the full middle name (discarded)

Real dev one-letter middles fall to a floor of 1.5-1.8% for voters born
after 1980 in both snapshots (current 1980s 2.1%, 1990s 1.8%, 2000s
1.5%), while generated stays near 5.5% (1980s 7.0%, 1990s 5.2%, 2000s
5.9%) because the flat per-person `middle_initial` 0.04 and the 2% noise
initial apply at every age. Tried moving that flat rate into the
age-shaped legacy curve (LEGACY_SHAPE raised by the same mass up to 1975
births, 1985 0.08 -> 0.12). Dev realism seeds 7-12 baseline
0.98769/0.98784/0.98756/0.98752/0.98774/0.98786 (mean 0.98770);
middle_initial 0 with the full offset 0.98753/0.98741/0.98794/0.98698/
0.98736/0.98807 (0.98755); the same with initial_completed 0.35 -> 0.28
mean 0.98743; middle_initial 0.02 with half the offset
0.98716/0.98763/0.98745/0.98797/0.98738/0.98784 (0.98757). On seed 7 the
young initial rate matched (1990s 1.9%, 2000s 1.9%) and one-letter
middles fell 6123 -> 5676 (5370 real), but length/middle_name barely moved
(its gap is mostly 4-6 vs 7-9 letters: 7-9 is 11056 vs 11762 real, men
21% vs 24.5%) and agreement/middle_name doubled (close 1400 -> 1590):
legacy initials get completed in the last snapshot, the flat ones do not,
so moving mass between them adds initial/full switches. Next candidates:
longer male middles (real MICHAEL, WILLIAM, ANTHONY, FRANKLIN, DOUGLAS,
LAWRENCE) and missing short fillers (JAY, RAE, JOY, LEA, LYN), surname
concentration.

## 2026-12-01: newer registrations carry a phone more often (discarded)

Real dev phone missing falls with how recent the registration is: active
records in the 2016 snapshot miss phone 62% (snapshot-only voters 67%,
voters in both 58%), current ones 51%; by birth decade 1920s 70%, 1950s
to 1970s 59-60%, 1990s 57%, 2000s 46%. Generated is flat at 58% in every
decade and snapshot. Tried a source `phone_trend`: the per-registration
phone missing rate moves by the trend per year of the last registration
update (voting age or 2000 at the earliest) relative to the first
snapshot. Dev realism seeds 7-12 baseline 0.98769/0.98784/0.98756/
0.98752/0.98774/0.98786 (mean 0.98770); -0.005 mean 0.98745; -0.01
0.98763; -0.02 0.98702; -0.01 with missing 0.42 0.98744; -0.01 with
missing 0.36, withheld 0.32 0.98718. At -0.01 on seed 7 agreement/phone
both missing 9282 -> 9404 (8902 real), exact 3103 -> 2983 (3477): the
extra per-record variation breaks the persistence between the two
records. Also tried the trend on the persistent withheld draw, keyed on
the voting-age year: -0.01 with withheld 0.14 mean 0.98727, -0.005 with
withheld 0.215 0.98762 (seed 7 1990s 54%, 2000s 52%). Real pairs have
phone present in both 29.3% vs 26.3% generated while the overall missing
rate matches, so the stronger gap is persistence (people who give a phone
keep giving it), not the time trend. Next candidates: phone presence
persisting across re-registrations, surname concentration (NC regional
names: STRICKLAND 0.09% real vs 0.01%, long 10+ surnames 5.2% vs 3.9%).

## 2026-12-01: girls get filler middle names more than boys (discarded)

Real dev middles (2+ letters, one word) are a `middle_names.txt` filler
24.0% of the time for men and 32.4% for women; generated 30.4% and 31.0%
from one `filler_middle_rate` 0.3. Real women's other middles are mostly
fillers off the list and maiden surnames (SMITH, JONES), while generated
women carry popular first names as middles (JENNIFER, LINDA, LISA,
PATRICIA at 4 per 1000 each, absent from the real top 45); men's real
middles are given names (MICHAEL 19.4, WILLIAM 12.3, SCOTT 11.5 per
1000). Tried splitting the rate by sex. Dev realism seeds 7-12 baseline
0.98769/0.98784/0.98756/0.98752/0.98774/0.98786 (mean 0.98770); female
0.32, male 0.235 0.98721/0.98741/0.98757/0.98805/0.98785/0.98779
(0.98765); female 0.31, male 0.22 0.98758/0.98807/0.98737/0.98783/
0.98760/0.98805 (0.98775). length/middle_name seeds 7/8/9 0.024/0.026/
0.028 baseline, 0.024/0.026/0.028 at 0.31/0.22 (0.020/0.028/0.028 at
0.32/0.235): moving a few points of mass between fillers and first names
does not touch the length gap, which is one-letter middles (6123 vs
5370) and too few 7-9 letter male middles. The mean gain is noise.
Also found agreement/state "close" (514 vs 0 real) is entirely
cross-state moves, not typos, already tried three times as out-of-state
removal. Real 2016-only voters miss phone 67% vs 52% current-only and
58% in both; generated is flat at 58%. Next candidates: a female
middle pool that excludes popular first names, longer male middles,
surname concentration.

## 2026-12-01: shared houses hold several housemates

Real dev household addresses with three or more residents who all have
different surnames are 3.9% of addresses (3: 1157, 4: 241, 5: 51, 6+: 74
of 38935), spread over every age, including student housing in Wilmington
with 10-34 young voters at one dorm address. Generated had 0.6%, since an
unpartnered head got at most one housemate, and too many two-person
addresses (39.2% vs 36.7%) and too few 5+ (1.1% vs 1.7%). Added a
population `extra_roommate_rate`: each housemate is followed by another at
that rate. Dev realism seeds 7-12 baseline 0.98738/0.98778/0.98799/
0.98753/0.98752/0.98753 (mean 0.98762); extra 0.2 at roommate 0.4 mean
0.98761; 0.3 at 0.4 0.98733; 0.3 at 0.35 0.98775 (residents_per_address
0.0236 -> 0.0143, surnames_at_shared_address 0.0087 -> 0.0061); 0.3 at
0.3 0.98819/0.98822/0.98791/0.98816/0.98865/0.98844 (0.98826). Kept 0.3 at
0.3, which keeps the housemates per unpartnered head near the old 0.4
(0.43). Six-seed means: residents_per_address 0.0236 -> 0.0074, agreement/zip
0.0135 -> 0.0085, concentration/last_name 0.0433 -> 0.0400, but
surnames_at_shared_address 0.0087 -> 0.0175 (all different 33.3% -> 31.7%
vs 33.4% real): fewer housemate households means fewer unrelated pairs.
Housemates still sit within eight years of the head, while real
all-different groups often span 30+ years (grown children with married
surnames, boarders). Next candidates: wider housemate age gaps, surname
concentration (national list overweights Midwestern names: SCHMIDT,
HANSEN, OLSON 3x real; NC names LOCKLEAR, STRICKLAND, ALSTON 10x short).

## 2026-12-01: housemates of any age (discarded)

Real dev addresses with exactly two residents of different surnames have
an age span of 0-4 years 40.9%, 5-9 17.7%, 10-19 16.1%, 20-29 13.1%, 30+
12.2% (three-resident all-different groups: 30+ 28.2%). Generated seed 7
had 52.1/28.3/2.8/7.0/9.8: housemates sit within eight years of the head,
and the 20+ spans come from children with another surname. Tried a
population `unrelated_age_roommate_rate`: a housemate's birth year is
drawn without regard to the head. Dev realism seeds 7-12 with the rate at
0 0.98833/0.98835/0.98840/0.98816/0.98776/0.98820 (mean 0.98820); any
adult age 0.3 mean 0.98769, 0.5 0.98819; within 25 years of the head 0.3
0.98792, 0.5 0.98850/0.98837/0.98842/0.98762/0.98777/0.98837 (0.98818).
At 25 years 0.5 seed 7 the two-resident spans become 46.9/26.5/7.7/9.5/
9.4, closer, but six-seed surnames_at_shared_address 0.0162 -> 0.0168,
agreement/zip 0.0104 -> 0.0129, birth_decade 0.0644 -> 0.0629: the
span is not scored directly and the scored statistics only move by
noise. Any-age housemates also die off before the snapshots and thin out
shared addresses. Next candidates: surname concentration (NC regional
names: LOCKLEAR, STRICKLAND, ALSTON short; SCHMIDT, HANSEN, OLSON long),
longer male middles.

## 2026-12-01: filler middle names follow birth-era fashion (discarded)

Real dev women's filler middles move with birth decade: MAE 15 per 1000
women born in the 1930s and none in the top ten after the 1950s, JEAN, SUE,
KAY, LOUISE fading after the 1960s, NICOLE 0 -> 39-44 per 1000 in the
1980s-1990s, MICHELLE and DAWN from the 1960s, GRACE and FAITH in the
2000s. Men: EUGENE, EARL, RAY, WAYNE older, ALEXANDER only from the 1980s.
Generated fillers are flat across eras (NICOLE 9 per 1000 for 1930s women).
Tried an optional birth-year window per `middle_names.txt` row (`1950-`,
`-1969`, `1930-1969`) for 23 women's and 12 men's fillers, plus FAITH from
1990, with names drawn from the table for the birth decade. Dev realism
seeds 7-12 baseline 0.98819/0.98822/0.98791/0.98816/0.98865/0.98844 (mean
0.98826); windowed 0.98793/0.98818/0.98807/0.98860/0.98822/0.98786
(0.98814). Six-seed means: length/middle_name 0.0254 -> 0.0233,
agreement/middle_name 0.0113 -> 0.0109, missing/middle_name 0.0072 ->
0.0063, but birth_decade 0.0640 -> 0.0658 from the shifted rng stream:
the middle statistics are not era-split, so era shifts in a 30% filler
share barely move them. Also found no source for regional surnames
(SSA state first-name files are blocked by ssa.gov from here). Next
candidates: surname concentration with an offline regional source, one-
letter middles (6159 vs 5370 real).

## 2026-12-01: clipped first names move to the formal name

Real dev voters born before 1975 are named MIKE 0.08 per 1000 people
(generated 0.59), BOB 0.05 (0.25), JIM 0.08 (0.34), BILL 0.11 (0.46), TOM
0.09 (0.35), RICK 0.07 (0.26), JEFF 0.11 (0.34), DON 0.24 (0.54), CHRIS
0.22 (0.52), while diminutives are not overweighted (JIMMY 0.90 vs 0.59,
BILLY 1.15 vs 0.85), and all nickname-table names together match (29.0
vs 29.8 per 1000). These come from the SSA first names themselves, not
the registry's nickname noise: people born before the 1980s applied for
a Social Security card themselves, often under the name they went by,
while the voter roll carries the legal name. Added `clipped_names.txt`
(31 male and 12 female clipped forms with their formal name) and a
population `clipped_name_rate`: for births before 1980 that share of a
clipped name's weight moves to the formal name. Dev realism seeds 7-12
baseline 0.98819/0.98822/0.98791/0.98816/0.98865/0.98844 (mean 0.98826);
0.7 0.98741/0.98846/0.98803/0.98788/0.98835/0.98834 (0.98808). Seeds
7-12 chose earlier parameters, so also fresh seeds 13-18: baseline
0.98770/0.98816/0.98772/0.98796/0.98811/0.98815 (0.98796); 0.7
0.98829/0.98805/0.98811/0.98910/0.98850/0.98887 (0.98849). Twelve-seed
mean 0.98811 -> 0.98828. Seeds 7-12 concentration/first_name 0.0200 ->
0.0166 and length/first_name 0.0198 -> 0.0166 on every seed (2-3
letters 1290 -> 1096 vs 1075 real on seed 7); the drops on seeds
7-12 are agreement/zip and street from the shifted rng stream (per-seed
spread 0.004-0.014). Next candidates: Southern diminutive given names
(JIMMY, BOBBY, TONY 1.3-2.5x real), surname concentration with an
offline regional source, one-letter middles.

## 2026-12-01: middle names avoid fashionable first names (discarded)

Real dev male middles overweight older or less fashionable names
relative to first names (per 1000 men: SCOTT 11.5 vs 2.6 generated,
DOUGLAS 5.4 vs 1.6, FRANKLIN 4.1 vs 0.6, LEWIS 3.5 vs 0.7, HENRY 4.1 vs
1.2, LAMONT 2.9 vs 0.2) and rarely use the fashionable ones (JASON 1.2 vs
4.3, JEFFREY 1.2 vs 4.4, JOSHUA 0.6 vs 3.5, GARY 0.6 vs 3.4). Women's are
similar (MARY 2.3 vs 8.5, KAREN 0.4 vs 3.5, LISA 0.3 vs 3.6, AMANDA 0.6
vs 3.7). The 70% of middles drawn from the person's own birth-decade
first-name table cause this. Tried two population parameters. First,
`middle_name_lag`: middles come from the first-name table some years
before the birth, as names honoring a parent or grandparent would. Dev
realism seeds 7-12 baseline 0.98741/0.98846/0.98803/0.98788/0.98835/
0.98834 (mean 0.98808); lag 15 0.98796, 25 0.98777, 30 0.98769, 40
0.98773, 50 0.98743. Older names are shorter, so on seed 7 at 30, 7-9
letter middles 11154 -> 10398 (11762 real) and length/middle_name
0.025 -> 0.042. Second, `middle_name_exponent`: middles come from the
first-name table with weights raised to a power. 0.8 0.98806, 0.65
0.98767/0.98851/0.98750/0.98811/0.98847/0.98790 (0.98803), 0.5 0.98787.
At 0.65 six-seed agreement/middle_name 0.0102 -> 0.0075, but
length/middle_name 0.0259 -> 0.0306 (seed 7 7-9 letters 11154 -> 10779,
one letter 6141 -> 6349). Both approaches change which names appear,
and no scored statistic measures middle-name identity. Their only scored
effect is to shorten middles. The real long middles are rarer names
(FRANKLIN, LAMONT, DOUGLAS, DANIELLE, MONIQUE) plus surnames used as
middles (SMITH 3.5 vs 0.9 per 1000 women, JONES, WILLIAMS, JOHNSON,
DAVIS 2-2.4 vs 0.3-0.7). Next candidates: surnames given as middle names
at birth (not the maiden name), which lengthens middles; men change
surname 3-14% of generated pairs vs under 1% real (two earlier tries
discarded; still the largest agreement/last_name driver).

## 2026-12-01: widowed and divorced female heads were married (discarded)

Surnames given as middles at birth are not a gap: surname-like middles
(in the surname table, not a given or filler name) among people born in
the 1990s-2000s are 26-48 per 1000 real women and 36-39 men, generated
31-35 and 41-44. The gap is older women: real 373/330/283/249/204 per
1000 for births in the 1900s/1920s/1940s/1950s/1960s, generated 64/61/48
/54, while generated men are already above real (127 vs 71 for the
1920s). Only a head's partner ever gets a birth surname, so unpartnered
female heads, a third of adult women and mostly widows or divorcees in
the real roll, never carry a maiden middle. Tried a population
`single_head_married_rate`: such a head gets her own birth surname and
takes the household surname at 20-30. Marriages inside 2000-2025 changed
the middle between snapshots (seed 7 agreement/middle_name 0.010 ->
0.026), so only marriages before the start year apply. Dev realism seeds
7-12 with the rate at 0 0.9883/0.9881/0.9887/0.9884/0.9879/0.9880 (mean
0.98823); 0.6 mean 0.98803; 0.85 0.9875/0.9887/0.9879/0.9877/0.9880/
0.9882 (0.98800). At 0.85 women's 1940s rate 48 -> 145 and seed 7-9
length/middle_name 0.026 -> 0.019, but agreement/middle_name 0.010 ->
0.016 and missing/middle_name 0.007 -> 0.010: a maiden middle replaces
a missing one, and maiden_middle 0.8 is redrawn at each new
registration, so a reregistered widow flips between her given and maiden
middle in about a third of pairs (real maiden middles are stable).
Next candidates: make maiden_middle a stable per-person choice the
registry rarely changes, then retry this; the partnered-female-head
surname fix with it.

## 2026-12-01: phone presence persists across re-registrations (discarded)

Real dev pairs at the same street have one phone missing 10.3% and both
present 39.7%; generated seed 7 16.9% and 33.8%, as the per-registration
missing draw (0.4) is redrawn at every update while only 0.29 is a
persistent withheld choice. Tried swapping them, withheld 0.4 and
per-registration missing 0.29, which keeps the per-record rate. Dev
realism seeds 7-12 baseline 0.98741/0.98846/0.98803/0.98788/0.98835/
0.98834 (mean 0.98808); swapped 0.98727/0.98619/0.98760/0.98712/0.98638/
0.98743 (0.98700). Seed 7 agreement/phone 0.032 -> 0.060: same-street
one missing 16.9% -> 11.6%, but both missing 49.2% -> 52.1% (50.0% real)
and movers 41.3% -> 45.6% (39.0% real). The phone gap is not persistence
but who has a phone: real pairs miss phone in 57.5% of their records vs
60.2% generated, while real 2016-only active voters miss 66.9% (current
pair records 51.9%, current-only 49.1%). Generated is flat at 58% across
pairs and singles. Next candidates: voters who leave the rolls (deaths,
departures) gave a phone less often than those who stay; surname
concentration with an offline regional source.

## 2026-12-01: old cohorts die before the start year

birth_decade was the worst statistic (seed 7 0.068): 1930s 3382 vs 2297
real, 1920s 1644 vs 1405, 1950s-1970s short. Heads are born uniformly
22-115 years before the end year, and the Gompertz hazard ran only from
the start year, so everyone born back to 1910 reached 2000 alive. Each
person born before the start year now survives to it with the
probability the same hazard gives (shared code). First tried hiding
those who did not entirely: dev realism seeds 7-12 baseline 0.98741/
0.98846/0.98803/0.98788/0.98835/0.98834 (mean 0.98808), new 0.98807/
0.98844/0.98825/0.98808/0.98805/0.98799 (0.98815, noise): 1910s 626 ->
300 and 1920s 1644 -> 1202 overshot (594/1405 real), as real 2016 rolls
keep long-dead voters. Kept letting them linger on snapshot rolls like
those who died after 2000: 0.98829/0.98845/0.98805/0.98824/0.98861/
0.98829 (mean 0.98832). Seed 7 birth_decade 0.068 -> 0.060 (1910s 543,
1920s 1271, 1930s 3009 vs 594/1405/2297 real), agreement/phone 0.032 ->
0.025. The 1990s excess (7579 vs 5727) remains; it needs grown
children to leave households. Next candidates: surname concentration
(0.046), one-missing zip pairs.

## 2026-12-01: men die younger than women (discarded)

Real dev records grow more female with age: F share of known sex by
birth decade 0.605 (1910s), 0.568 (1920s), 0.543 (1930s), 0.535
(1940s), then 0.53-0.54. Generated is flat at 0.51-0.54, since the
Gompertz hazard ignores sex. Tried a sex gap on the log hazard (shared
code): base -10.2 minus the gap for women, plus for men. Dev realism
seeds 7-12 baseline 0.98829/0.98845/0.98805/0.98824/0.98861/0.98829
(mean 0.98832); gap 0.2 0.98832/0.98821/0.98774/0.98767/0.98827/0.98824
(0.98807); 0.15 0.98787/0.98812/0.98801/0.98816/0.98865/0.98791
(0.98812); 0.1 0.98847/0.98811/0.98856/0.98839/0.98794/0.98864
(0.98835, noise). At 0.2 the 1920s share reached 0.628 and 1930s 0.587,
overshooting, as real rolls keep dead voters. At 0.1 on seed 7 sex
0.012 -> 0.0002 (F 25373, M 22399 vs 25380/22403 real), but
birth_decade 0.060 -> 0.062 (more deaths: 1930s-1960s fall, 1990s 7579
-> 7793) and surnames_at_shared_address 0.013 -> 0.015 (widows living
alone). The sex fix is right but costs as much in ages. Other gap seen:
sex U rises with youth in real records (5.6% 1980s, 10.1% 1990s, 12.3%
2000s, 1-1.4% before 1950) vs flat 4-5% generated. Next candidates:
retry the sex gap together with fewer deaths overall (a lower base),
sex U by birth cohort.

## 2026-12-01: sex U by registration year (discarded)

Real sex U rises with youth (pairs: 0.5% 1930s, 1.4% 1940s, 2.8% 1960s,
5.6% 1980s, 10.1% 1990s, 12.3% 2000s) and lives mostly in the current
record: current 2.5% (1930s) to 14.0% (1990s), 2016 snapshot 0.5% to
3.8%. Pairs with one U 1.0% (1930s) to 10.2% (1990s), both U 0.4-1.6%.
Generated is flat at 4-5% U, 1U 5%, 2U 1.5-2.4%. Tried a registry
`registered_missing` table for sex, interpolated at the registration
year (floored at the year the voter came of age) and drawn once per
registration: 0.004 by 1980, 0.03 at 2008, 0.07 at 2016, 0.15 at 2024,
withheld sex 0.017 -> 0.004. Seed 7 dev realism 0.9883 -> 0.9845 keyed
on any update (move or reregister), U 8-10% at every age (agreement/sex
0.072, sex 0.050); 0.9859 keyed on moves only, U 4.5% (1910s) to 8.7%
(1990s). The gradient needs mobility that falls with age: real pairs
keep their normalized street 11% (1920s), 35% (1930s), 54% (1940s), 58%
(1950s), 53% (1960s), 41% (1970s), 23% (1980s), 22% (1990s); generated
is flat at 28-34%, as households move at move_rate 0.1 whatever their
age. Next candidates: age-dependent household move rate (shared code),
then retry this keyed on moves.

## 2026-12-01: household moves fall with the head's age (discarded)

Real dev pairs keep their street, city, and zip far more often when old:
street/city/zip kept 0.63/0.77/0.73 (1930s), 0.64/0.78/0.74 (1940s),
0.59/0.74/0.70 (1950s), 0.50/0.68/0.62 (1960s), 0.35/0.57/0.50 (1970s),
0.19/0.43/0.34 (1980s), 0.21/0.45/0.36 (1990s); overall 0.418/0.613/
0.548. Generated seed 7 is flat at 0.35/0.57/0.48 from the 1930s to the
1990s (overall 0.376/0.589/0.504), as households move at move_rate 0.1
whatever the head's age. Tried a household rate decaying with head age
(shared code): settled + (young - settled) * exp(-(age - 20) / decay),
with units adding 0.1. Dev realism seeds 7-9 baseline 0.98829/0.98845/
0.98805 (mean 0.98826). young/settled/decay 0.3/0.045/14 0.9825 (seed
7, too few moves); 0.45/0.05/18 0.9853 (gradient close, overall street
0.345, too many moves); 0.35/0.04/18 0.9863/0.9869/0.9868; 0.3/0.04/22
0.9876/0.9885/0.9881 (0.98807); 0.25/0.045/25 0.9876/0.9881/0.9884
(0.98803); 0.3/0.05/18 0.9868/0.9882/0.9870; 0.28/0.035/30 0.9865/
0.9871/0.9870; 0.35/0.045/15 0.9847/0.9847/0.9851 (best match by
decade: 1940s 0.60, 1980s 0.32, 1990s 0.21). The by-decade gradient
can be matched, but agreement/street, city, and zip are scored over all
pairs. Generated pairs are too young (the 1990s excess), and young adults
are children who move with their parents' household, so any steep curve
gets the overall move share wrong. Only mild curves stay at baseline.
Next candidates: grown children leave to form their own households
(fixes the 1990s excess and their mobility), then retry this.

## 2026-12-01: first names follow North Carolina births (discarded)

Real dev first names lean Southern: per 10000 records JAMES 174 vs 147
generated, WILLIAM 132 vs 108, BOBBY 16 vs 7, JERRY 24 vs 15, WANDA 16
vs 8, BRENDA 32 vs 22, while MICHAEL 140 vs 156, JOSEPH 63 vs 73,
DANIEL 48 vs 59, PATRICK, NICHOLAS, KATHLEEN run high. ssa.gov blocks
the SSA state files, but the Wayback Machine serves namesbystate.zip
(web.archive.org/web/2019id_/https://www.ssa.gov/oact/babynames/state/
namesbystate.zip, NC 1910-2018, names with 5+ births a year). Tried
build-names.sh redistributing each decade and sex's national top-1000
mass among the same names by NC birth counts, mixed with the national
weights at a native share (the `*` row and rare pool unchanged). Dev
realism seeds 7-12 baseline 0.9883/0.9885/0.9881/0.9882/0.9886/0.9883
(mean 0.98833); native 0.6 0.9879/0.9880/0.9882/0.9877/0.9877/0.9881
(0.98793); 0.3 0.9886/0.9890/0.9879/0.9877/0.9884/0.9887 (0.98838,
noise). At 0.6 on seed 7 BOBBY and JAMES rose as intended, but
length/first_name 0.017 -> 0.021 (7-9 letters 16405 -> 16296, 10+ 620
-> 581, real 17133/746) and concentration/first_name 0.012 -> 0.019
(top 1 819 -> 913, real 854): NC-born names are shorter and more
concentrated, while the real length gap is long names. The voters'
regional mix is real but the scored statistics do not reward it, and
the long-name gap must come from elsewhere (inventive spellings,
CHRISTOPHER 79 vs 71, ELIZABETH, MARGARET, JONATHAN). Next candidates:
regional surnames from the same archive route (Census surnames have no
state split; none found yet), the 1900s birth decade (37 vs 141 real).

## 2026-12-01: deadwood lingers only if alive when the rolls began (discarded)

Real dev 2016 snapshots hold voters born up to 1900 (age 116), thinning
going back: per year 1914 594, 1910 377, 1905 161, 1901 79 (pairs file),
and birth_decade 1900s 141 vs 37 generated, as heads are at most 115 at
2025 (born 1910). Tried, all shared code: heads up to 125, partners
clamped to that, people who die before the start year get a real death
year (Gompertz inverse) instead of start - 1, and a lingering rate that
depends on the death year. MAX_AGE 125 alone pushed the 1930s 3009 ->
3450 (2297 real) through children of the new old heads; giving heads
over 115 no children fixed that (2918). Dev realism seeds 7-9 baseline
0.9883/0.9885/0.9881 (mean 0.98830). No decay, lingering 0.3: 1900s 500,
1910s 625, 0.9880/0.9881/0.9874. Lingering halving every h years dead:
0.4/h20 1900s 281, 1910s 436, 0.98780; 0.7/h6 112/342, 0.98793; 0.9/h5
72/346, 0.98850; exponential decay cannot keep the 1910s while cutting
the 1900s. Lingering only for voters alive at a cutoff year (the
statewide rolls): 0.3/1995 123/396, seeds 7-12 0.9883/0.9885/0.9886/
0.9876/0.9881/0.9881 (0.98820, baseline 0.98833); 0.4/1993 197/537,
0.9888/0.9882/0.9883/0.9872/0.9887/0.9891 (0.98838, noise). The 1900s
gap is only 104 records of 50000; birth_decade is dominated by the 1930s
and 1990s excess and the 1950s-1960s shortfall. Decay with h, no MAX_AGE
change, 0.4/h20 0.98843 (noise, 1900s unchanged). Next candidates:
grown children form their own households (the 1990s excess and old
heads' children), then retry the 1900s with the 1995 cutoff.

## 2026-12-01: voters who move out of state are cancelled

Real dev pairs never disagree on state (17938 exact, 2062 one missing),
while generated had 541 close from moves across a state line, which a
state registry never records. Real removals also fall less with youth
than generated: pairs with one record removed by birth decade 1970s
4.4%, 1980s 4.4%, 1990s 5.8% real vs 3.9%, 2.5%, 1.9% generated, since
the age-blind `removed` rate (0.02) stood in for cancellations. New
source rate `moved_away`: a voter whose last-snapshot address is in
another state than the first is removed in the last snapshot. Unlike the
earlier attempt, `removed` now goes to 0: deaths and departures account
for the removals. Dev realism seeds 7-12 baseline 0.98829/0.98845/
0.98805/0.98824/0.98861/0.98829 (mean 0.98832); moved_away 1.0 with
removed 0.02 0.9857 (seed 7, one missing 2483); 1.0/0.004 0.98810/
0.98898/0.98750/0.98827/0.98831/0.98857 (0.98829); 1.0/0 0.98894/
0.98940/0.98813/0.98833/0.98828/0.98876 (0.98864, kept); 0.8/0
0.98942/0.98891/0.98885/0.98901/0.98885/0.98979 (0.98914); 0.7/0
0.98878; 0.6/0 0.98833; move_rate 0.115-0.12 with it 0.9850-0.9863
(seeds 7-9). 0.8 scores best but keeps state changes real rolls never
show, and its gain is cross-state pairs padding city and zip
"different" (seed 7 at 1.0: city different 6162 vs 6815 real, zip 4385
vs 4702), so kept 1.0. Seed 7 agreement/state 0.027 -> 0, removed by
decade 1980s 4.5%, 1990s 3.9%; agreement/city 0.014 -> 0.033 (close
251 vs 10 real stays). Next candidates: why generated city "close" is
25 times real (similar city names in the gazetteer), more in-state moves
for the young.

## 2026-12-01: moves reach distant towns in the state

Real dev pairs that keep their state but change street change city about
69% of the time (city different 6815 of 17938 non-removed pairs, street
different 9938), generated 63% (seed 7 different 6162, with 251 more
"close" that are only snapshot typos), and the extra real city changes
land in another zip prefix (zip different 4702 vs 4385, close 3337 vs
3421). A move stayed in the same city 40% of the time, went to a town
sharing the zip prefix 42%, elsewhere in the state 14.4%, and out of
state 3.6%. Changed the gazetteer constants to 35% same city, the same
42% nearby and 3.6% out of state, and 19.4% to a distant town in the
state (SAME_CITY 0.35, NEARBY 0.646, SAME_STATE 0.843). Dev realism
seeds 7-12 baseline 0.98894/0.98940/0.98813/0.98833/0.98828/0.98876
(mean 0.98864); new 0.98929/0.98939/0.98901/0.98961/0.98930/0.98940
(0.98933). Seed 7 city exact 11444 -> 11102 (11113 real), different
6162 -> 6629 (6815), zip exact 10051 -> 9727 (9898), different 4385 ->
4830 (4702); agreement/city 0.033 -> 0.020. Lowering SAME_CITY alone to
0.3 (0.98804) also raised out-of-state moves (removals); 0.3 with the
same out-of-state share but the gain sent to nearby towns (0.98857)
overshot zip close (3869). Next candidates: retry validated registry
addresses (no city or zip typos) now that city changes are near real.

## 2026-12-01: voters registered after the first snapshot leave the middle name blank (discarded)

Real dev records miss the middle name 7.9% of the time (generated 7.0%),
but the gap sits in voters seen once: records only in the current
snapshot miss it 12.9% (by birth decade 1950s 13.1%, 1970s 15.8%, 1990s
10.9%, 2000s 12.4%) and only in 2016 8.3%, while voters in both
snapshots miss it about 6% in either snapshot. So newer registrations
(DMV and online forms after 2016) often leave the middle blank, and an
in-state move keeps the old registration's middle. Generated misses it
7% flat whatever the record count. Tried a registry rate
`late_middle_blank`: a voter who comes of age after the first snapshot
persistently has no middle name. Dev realism seeds 7-12 baseline
0.98929/0.98939/0.98901/0.98961/0.98930/0.98940 (mean 0.98933); 0.07
0.98964/0.98921/0.98946/0.98947/0.98930/0.98939 (0.98941); 0.15
0.98980/0.98953/0.98954/0.98889/0.98950/0.98901 (0.98938); 0.25
0.98892. At 0.15 on seed 7 missing/middle_name 0.0089 -> 0.0005 (3905
missing vs 3928 real), but agreement/middle_name 0.0084 -> 0.0119 (both
missing 1169 vs 991 real, partly the rng stream shifting) and the gain is
noise. Generated people who come of age after 2016 are few, and the real
late registrants are mostly adults who moved into the state, which the
generator does not model (in-migrants appear on no first snapshot).
Next candidates: in-migrants who join the registry after the first
snapshot (current-only voters of every age), then retry this on them;
retry validated registry addresses.

## 2026-12-01: young adults register late for the first snapshot, retried (discarded)

Real dev pairs hold 10.3% voters born in the 1990s, generated 16.5%
(seed 7 birth_decade 1990s 7515 records vs 5727 real), and real 2016
records thin out by years past 17: 0.25, 0.49, 0.59, 0.76, 0.83 of the
1980s level at 1, 2, 3, 4, 7 years, which a yearly 0.75 chance of still
being unregistered fits. Retried the lag now that moves and removals
changed: a snapshot source rate `unregistered`, a geometric lag after
min_age drawn once per person and source, so a voter is in the first
snapshot (and its duplicates) only once registered; the current snapshot
is unchanged. A first try made unregistered voters who later changed
state into lone removed records (agreement/state 0.0006 -> 0.011), so
`moved_away` then required enrollment at the first snapshot, which alone
moved seeds 7-12 from 0.98933 to 0.98945 (noise; it also stops voters who
came of age after 2016 being cancelled). With that, seeds 7-12: 0.0
0.9895/0.9898/0.9893/0.9898/0.9889/0.9894 (mean 0.98945); 0.5 0.98938;
0.75 0.9886/0.9886/0.9894/0.9894/0.9890/0.9898 (0.98913); 0.8 before the
fix 0.98853. At 0.75 on seed 7 birth_decade 0.057 -> 0.050 (1990s 7621
-> 6930), but city 0.010 -> 0.019, zip 0.014 -> 0.023, street exact
7669 -> 7522 (7556 real), surnames_at_shared_address 0.015 -> 0.022 and
last name 0.030 -> 0.034: the lost young pairs are the movers and
newlyweds. The 1990s excess sits in pairs, not in lag: 1990-1993 births
were adults years before 2016, and the generated single/pair mix is off
(generated people are 43% pairs, 55% current only, 2% 2016 only; real
35%, 26%, 39%, since removed voters are later purged). Next candidates:
purged removals (2016-only voters) with a lower current-only rate, then
retry the lag.

## 2026-12-01: voters purged from today's rolls appear only in 2016 (discarded)

Real dev voters are 39.5% only in the 2016 snapshot (149897 of 379457,
all with an NC address, 67% without phone; born 1920s 8%, 1930s 8%,
1960s 19%, 1990s 5%), 25.7% only current (born 1990s 25%, 2000s 32%),
and 34.8% in both. Generated on seed 7: 55% single (nearly all current
only, spread over every birth decade), 43% pairs, since a person with
one record from record_count gets only the last snapshot. Tried first
forcing at least two records per person (the first-snapshot record is
certain for those on its rolls): seed 7 0.9893 -> 0.9829
(residents_per_address 0.007 -> 0.100, as 100000 records then hold 52000
people instead of 65000). Then a snapshot rate `purged`, drawn once per
person and source for voters adult at the first snapshot: their only
record is a first-snapshot one. Baseline seeds 7-9 0.9893/0.9894/0.9890
(mean 0.98923). With purged duplicates kept at `duplicate`: 0.2 mean
0.98513 (street exact 7681 -> 8640, the duplicates are same-street
pairs). Without duplicates: 0.1 0.98827; 0.2 0.98673; 0.4 0.98330. At
0.2 on seed 7 agreement/zip 0.009 -> 0.035 and birth_decade 0.059 ->
0.064: removed pairs keep their count while ordinary pairs shrink, and
purged voters of every age add old records. With mean_records_per_person
raised to cut current-only singles: 0.2/2.5 0.98800; 0.3/3.0 0.98507;
0.0/2.5 0.98727. The real single/pair mix is coupled to records per
person and to who leaves (the dead and the young movers), so neither
lever alone helps. Next candidates: current-only voters as late
registrants and in-migrants with record_count no longer deciding
snapshot presence, then purged 2016 voters drawn from movers and the
dead rather than uniformly.

## 2026-12-01: registry addresses are validated, retried after cross-town moves (discarded)

Retried now that moves reach distant towns (seed 7 city different 6629 vs
6815 real). City close is still 219 vs 10 real, all snapshot typos
(DLLAS/DALLAS at the same street). Tried a source flag
`validated_address`: the registry still draws the snapshot typo on city
and zip but discards it. Dev realism seeds 7-12 baseline
0.98929/0.98939/0.98901/0.98961/0.98930/0.98940 (mean 0.98933); new
0.98908/0.98949/0.98855/0.98949/0.98897/0.98949 (0.98918). On seed 7
city close 219 -> 0, exact 11102 -> 11320 (11113 real); zip exact 9727
-> 9904 (9898), different 4830 -> 4703 (4702), close 3393 -> 3343
(3337), so zip now matches. But residents_per_address 0.007 -> 0.022:
one-resident addresses 20388 -> 19292 (real 45.8% of addresses,
generated 45.5% -> 44.0%), since a mistyped city or zip had made a lone
address. Third failure for the same reason: generated households hold
too few people living alone, and typos were hiding it. Next candidates:
more one-person households (real singles at an address, widowed and
never-married adults) without typos, then retry this; surname
concentration; agreement/last_name (different 890 vs 1511 real).

## 2026-12-01: landlines keep their number on a move within the city

Real dev pairs at a different street with a phone in both snapshots keep
the same number 36-40% of the time in every birth decade (1930s through
1990s); generated kept it 30-35%, since a household landline (15% of
people) got a new number on every move, even down the same street. Local
number portability keeps a landline number within its area, so a
household's landline now changes only when it moves to another city (the
phone draw is still made, so the rng stream is unchanged). Dev realism
seeds 7-12 baseline 0.98929/0.98939/0.98901/0.98961/0.98930/0.98940
(mean 0.98933); new 0.98929/0.98949/0.98935/0.98934/0.98944/0.98932
(0.98937), within noise. On seed 7 movers keep 35-40% by decade (real
36-40%) and agreement/phone exact 3156 -> 3266 (3477 real), but
different fell 2155 -> 2043 (2392 real), so the six-seed agreement/phone
distance stayed 0.0235 -> 0.0238: the remaining phone gap is presence
(both present 26% of generated pairs vs 29.3% real; both missing 9307 vs
8902), not change. Next candidates: phone presence (tried once as
persistence across re-registrations); surname change by sex (generated
men change 3-10% of pairs, real under 1%; tried three times, losses in
surnames_at_shared_address and middle names); birth_decade 1990s excess.

## 2026-12-01: men die younger than women, with a lower base (discarded)

Retried the sex gap on the Gompertz log hazard (women base - gap, men
base + gap, shared code) with the base lowered so deaths overall do not
rise. Dev realism seeds 7-12 baseline 0.98929/0.98949/0.98935/0.98934/
0.98944/0.98932 (mean 0.98937); base/gap -10.2/0.1 mean 0.98905;
-10.25/0.1 0.98919/0.98942/0.98940/0.98865/0.98995/0.98968 (0.98938,
noise); -10.2/0.15 0.98911; -10.27/0.15 0.98922; -10.35/0.15 0.98912;
-10.3/0.2 0.98907; -10.4/0.2 0.98889. At -10.25/0.1 six-seed sex 0.0082
-> 0.0025 and surnames_at_shared_address 0.0187 -> 0.0156 (more widows
alone), F share by decade on seed 7 1920s 0.549 -> 0.568 and 1930s 0.532
-> 0.560 (real 0.568/0.543), but birth_decade 0.0590 -> 0.0597 and
agreement/phone 0.0238 -> 0.0279 from the shifted rng stream. Larger
gaps overshoot old women and push birth_decade up (0.2: 0.067). The sex
gradient is real but worth about 0.0005 of realism, inside seed noise.
Also measured surname change between snapshots by sex: generated men
still change 3-11% of pairs by decade (real 0.2-1.2%) and women 1970s-
1980s only 4-5% (real 16-26%), from husbands of female heads taking her
name (three tries discarded). Next candidates: that fix together with
couples who marry after moving in sharing an address under two surnames
(the surnames_at_shared_address loss of earlier tries), short female
fillers (RAE, JOY, LYN, MAE: 2-3 letter middles 9.2% of real women vs
6.8%).

## 2026-12-01: women's short Southern filler middles

Real dev women carry a 2-3 letter middle name 9.2% of the time vs 6.8%
generated. The gap is the three-letter fillers missing from the
hand-written table: per 1000 real women RAE 2.8, JOY 1.9, LEA 1.4, LYN
1.3, MAY 1.0, FAY 0.7, DEE 0.5 vs 0-0.6 generated (only via the first
name table). Added them to `middle_names.txt` at weights matching those
rates within the 30% filler share (Rae 0.8, Joy/Lea/Lyn 0.4, May 0.3,
Fay 0.2, Dee 0.15), taking share from the longer fillers. Dev realism
seeds 7-12 baseline 0.98929/0.98949/0.98935/0.98934/0.98944/0.98932
(mean 0.98937); new 0.98915/0.98943/0.98949/0.98925/0.98984/0.98920
(0.98939). Six-seed length/middle_name 0.0254 -> 0.0216,
agreement/middle_name 0.0090 -> 0.0087, birth_decade 0.0590 -> 0.0575,
agreement/phone 0.0238 -> 0.0259 (rng stream shift). Women's ANN (29.8
vs 38.5 per 1000) and LEE (9.0 vs 12.9) remain short, and one-letter
middles are still too common (13.5% vs 11.7%). Next candidates: Ann and
Lee weight for women born before 1970; surname concentration (real NC
regional names such as STRICKLAND, SINGLETARY, FUNDERBURK run 3x the
national rate, which needs a regional source, not the dev records).

## 2026-12-01: older registrations hold only the birth year

Real dev pairs differ by one birth year (the 2016 age read back) 0.24-
0.38% of the time for births from 1950, the January 1 share, but 0.65% in
the 1940s, 1.00% in the 1930s, 2.06% in the 1920s and 4.3% in the 1910s,
doubling about every decade older; generated stayed at 0.1-0.5% in every
decade (seed 7 1930s 0.08%). Older voters were registered from records
that held only the birth year, which the registry stores as January 1.
New source rate `year_only`, drawn once per person and source, times 2 per
decade born before 1945 (the first-initial gradient, now shared as
`legacy_gradient`). Draws no randomness from the main stream. Dev realism
seeds 7-12 baseline 0.98915/0.98943/0.98949/0.98925/0.98984/0.98920 (mean
0.98939); 0.0035 0.98918/0.98940/0.98951/0.98927/0.98987/0.98921
(0.98941); 0.005 0.98939. At 0.0035 agreement/birth_year 0.0012 ->
0.0008 (six-seed mean), seed 7 off-by-one 1920s 1.11%, 1930s 0.78%, 1940s
0.56%. Generated pairs still mistype a birth year digit (1980/1880,
1976/1946) 0.13% of the time vs 0.03% real, which is most of the
remaining agreement/birth_year different (39 vs 28). Next candidates:
fewer digit typos in registry birth years; surname concentration;
birth_decade 1990s excess.

## 2026-12-01: fewer sons named after their fathers (discarded)

Real dev men carry a generational suffix by birth decade 12.5% (1920s-
1930s), 14.5% (1940s), 13.0% (1950s), 12.9% (1960s), 11.2% (1970s),
10.3% (1980s), 8.2% (1990s), 5.8% (2000s): naming a son after his
father has declined. Generated men are flat at about 10.5%. Tried
scaling `suffix_rate` by a birth-year shape (1.1 at 1945, 1.0 at 1965,
0.8 at 1985, 0.45 at 2005), which reproduces the gradient on seed 7
(1940s 12.0%, 1990s 7.5%, 2000s 5.4%). Dev realism seeds 7-12 baseline
0.98918/0.98940/0.98951/0.98927/0.98987/0.98921 (mean 0.98941); rate
0.12 0.98920; 0.14 0.98936; 0.15 0.98928 (agreement/suffix 0.0049 ->
0.0087/0.0022/0.0025). Moving the suffix draw off the main stream onto
a per-person seeded rng: flat 0.12 (stream change only) 0.98925, shaped
0.14 0.98938, agreement/suffix 0.0059 -> 0.0017. Seeds 13-18 baseline
0.98950, flat 0.98942, shaped 0.14 0.98946 (main stream 0.98945),
agreement/suffix 0.0043 -> 0.0015. Each stream change costs
birth_decade about 0.003 on both seed sets (seeds 13-18 0.0586 ->
0.0607-0.0618), more than the suffix gain, so the phenomenon is worth
about +0.0001 net of the stream and does not beat the baseline. Retry
together with a change that moves the stream anyway, using the per-person
suffix rng and rate 0.14. Next candidates: fewer digit typos in registry
birth years; surname concentration; birth_decade 1990s excess.

## 2026-12-01: registry birth years misread by a year or two (discarded)

Real dev pairs differ by 2+ birth years (excluding the 1899 placeholder)
0.117% of the time, and the gaps are small corrections: 2 years 42, 3 20,
4 8, 5-9 21, decade multiples 26 (10x-50x), other 17 of 134; changed
digits are the last one 77 times, the tens 25, never the century.
Generated `Date::mistyped` replaces any of eight digits uniformly, so
year typos hit 0.20-0.22% of pairs, half in the tens digit, with century
flips (1880/1980, 1913/1993) and no 2-3 year preference. Tried sending
25% of typos to a misread year (75% a gap of 2 plus a geometric run of
halves capped at 9, 25% a decade slip of 10-50) and the rest to month and
day digits only, on the per-person typo rng. Seed 7-8 gaps of 2+ then
0.11-0.12% with the real shape. Dev realism seeds 7-12 baseline
0.98918/0.98940/0.98951/0.98927/0.98987/0.98921 (mean 0.98941), new
0.98916/0.98943/0.98951/0.98925/0.98986/0.98921 (0.98940); seeds 13-18
baseline 0.98950, new 0.98949, agreement/birth_year 0.0007 -> 0.0011.
The stat buckets only exact/close/different, and real different (28 of
20000) also holds 2016 records whose year was the 1899 placeholder (61
pairs, 0.053%), which generated pairs never show (UNDATED_DOB 1900 only
reaches records outside pairs), so lowering different without the
placeholder overshoots. Generated close is also high (0.41-0.44% vs
0.375%). Next candidates: the 1899 placeholder year in 2016 snapshots of
living voters, then retry this misread-year model with it.

## 2026-12-01: living voters with a placeholder birth date in 2016 (discarded)

Real dev pairs show the 1899 placeholder in the 2016 record 61 times of
109432 (0.056%), none with a phone. In 25 the current record still holds
1900 (1900 vs 1899 counts as close); in 36 the registry has since filled
the birth date, by today's decade 1920s 0.41%, 1930s 0.26%, 1940s 0.11%,
1950s 0.014%, none later. Generated pairs never carry it: `undated` only
reaches voters gone from the last snapshot. Tried source rates
`undated_living`, per person, times `legacy_gradient` squared (doubling
every five years before 1945), placing 1900-01-01 in earlier snapshots of
voters alive at the end, and `undated_kept` 0.4 keeping it in the last
snapshot too. At 0.004 seed 7 gives 14 such pairs of 22396 (7 kept, 7
filled; real-equivalent 12.5). Dev realism seeds 7-12 baseline
0.98918/0.98940/0.98951/0.98927/0.98987/0.98921 (mean 0.98941), new
0.98916/0.98937/0.98948/0.98924/0.98983/0.98917 (0.98937);
agreement/birth_year 0.0008 -> 0.0018, birth_decade unchanged 0.0575.
Generated birth-year agreement per 20000 pairs on seeds 7/8 was already
different 45.5/40.6 and close 86.6/88.3 (real 28 and 75); the placeholder
raises them to 51.8/54.7 and 92.9/97.1. The excess different comes from
`Date::mistyped` year digit typos, so this only pays once those shrink.
Retry together with the misread-year model of the previous entry (typos
to month and day digits, 25% to a small year gap), which lowered
different and needed this placeholder to avoid overshooting. Next
candidates: that combined retry; surname concentration; birth_decade
1990s excess.

## 2026-12-01: registry birth years misread, and placeholders for living voters

Combined retry of the two previous discarded entries. Registry birth date
typos now replace only month or day digits, and `year_misread` 0.25 of
them misread the year instead (75% a gap of 2 plus a run of halves capped
at 9, 25% a decade slip of 10-50), on the per-person typo rng.
`undated_living` 0.004 times `legacy_gradient` squared places 1900-01-01
in the 2016 snapshot of voters alive at the end, `undated_kept` 0.4 keeps
it in the last one. The living placeholders add to the 1890s birth
decade, so `undated` (purged voters) drops from 0.1 to 0.08 (0.06 0.98940,
0.07 0.98941, 0.08 0.98942, 0.09 0.98941). Baseline with `undated` 0.08
alone scores 0.98941, so the retune is not the gain on its own. Dev
realism seeds 7-12 baseline 0.98941, new
0.98918/0.98941/0.98954/0.98930/0.98986/0.98921 (0.98942); seeds 13-18
baseline 0.98950, new 0.98951. Seed 7/8 birth-year agreement per 20000
pairs different 39/45 -> 26/38, close 75/91 -> 78/97 (real 28 and 75);
agreement/birth_year mean 0.00075 -> 0.00078 (7-12), 0.00067 -> 0.00061
(13-18). The gain is small and within noise per seed but positive on both
sets. Next candidates: fewer sons named after their fathers on the
per-person suffix rng (rate 0.14); surname concentration; birth_decade
1990s excess.

## 2026-12-01: registry addresses are validated, with fewer couples

Third try of the validated-address idea, after moves across towns and
shared houses landed, as the last entry on it asked. Real dev pairs at
the same street almost never differ in city or zip, and city close is 10
per 20000 pairs vs 212 generated, all snapshot typos. New source flag
`validated_address`: the registry drops the snapshot typo on city and zip,
still drawing it so the rng stream is unchanged. Alone, dev realism seeds
7-12 baseline 0.98918/0.98941/0.98954/0.98930/0.98986/0.98921 (mean
0.98942), new 0.98912/0.98949/0.98952/0.98933/0.98935/0.98941 (0.98937);
seeds 13-18 baseline 0.98951, new 0.98952. agreement/zip and city fell
(seed 7 0.0124 -> 0.0026, 0.0112 -> 0.0076) but residents_per_address
rose 0.006 -> 0.021: typos split addresses into fake one-resident ones,
standing in for the one-person households generated lacks (1 resident
44.0% vs 45.8% real without the typos, 2 residents 37.9% vs 36.7%). Fewer
partnered heads fill that: `partner_rate` 0.55 -> 0.5 in the shared
population (NC married plus cohabiting households are about half).
partner 0.5 alone 0.98874/0.98983/0.98970/0.98957/0.98952/0.98963
(0.98950, noise); both 0.98911/0.99025/0.99022/0.99043/0.99014/0.99010
(0.99004), seeds 13-18 0.98951/0.99028/0.98969/0.99009/0.98915/0.99048
(0.98987 vs 0.98951); partner 0.45 with validation 0.98980. Seed 7 city
close 212 -> 0, zip exact 9652 -> 9920 (9898 real), 1 resident 20438 ->
19821 (17813). Next candidates: one-person households (still short),
surname concentration, birth_decade 1990s excess.

## 2026-12-01: registry phones are keyed once per registration

Real dev pairs with a phone in both snapshots that differ by one or two
digits (agreement/phone close, 37 per 20000 pairs vs 72 generated) are
nearly all voters who moved (195 of 203 in 114149 pairs) and are all
substitutions or swaps: real phones are 10 digits (98.8%, 7-digit local
numbers 1.2%, never 11). Generated close phones were mostly same-street
per-record typos, half of them inserting or dropping a digit (seed 7: 92
nine-digit and 109 eleven-digit phones). New source flag
`validated_phone`: a snapshot source's phone typo is drawn per person,
source, and registration year (the year that already sets phone
presence) and replaces one digit, so it persists until the voter
re-registers; the per-record typo is still drawn so the rng stream is
unchanged. Dev realism seeds 7-12 baseline
0.98911/0.99025/0.99022/0.99043/0.99014/0.99010 (mean 0.99004), new
0.98917/0.99027/0.99028/0.99048/0.99020/0.99012 (0.99009); seeds 13-18
baseline 0.98987, new 0.98955/0.99035/0.98974/0.99015/0.98919/0.99055
(0.98992). Better on all 12 seeds; only agreement/phone moved (mean
0.0262 -> 0.0248). Seed 7 phone close 72 -> 23 (37 real), all movers.
Real moved close is still higher (0.17% of pairs vs 0.07%), with many
two-digit differences, likely new numbers in the same exchange. Next
candidates: 7-digit local phones without the area code (1.2% of real
records), surname concentration, birth_decade 1990s excess.

## 2026-12-01: sex is left blank on newer registration forms

Real dev pairs with a known sex in 2016 have `U` in the current record
mostly when the voter moved: by birth decade 1.4% (1920s) to 10.5%
(1990s) for movers, 0.3% to 4.2% at the same street. Sex `U` is 0.5-3%
of 2016 records but 10-16% of current-only (new since 2016) records, and
both-`U` pairs are 0.56% of pairs vs 1.81% generated, where the 2.8%
missing was drawn per record and 1.7% of voters withheld it for good.
New snapshot source map `recent_missing`: the field's missing draw is
keyed once per registration (the household's last move or the voter
reaching min_age) with that rate for forms after the first snapshot year,
the `missing` rate before; the per-record draw is still made so the rng
stream is unchanged. Keying on the phone's registration year (which
includes yearly `reregister` updates) made most voters recent: seeds
7-12 0.98827 to 0.98904. Keyed on moves, sex missing/withheld/recent,
seeds 7-12 baseline 0.98917/0.99027/0.99028/0.99048/0.99020/0.99012
(mean 0.99009): 0.028/0.005/0.06 0.98942/0.99029/0.99041/0.99069/
0.99026/0.99019 (0.99021); 0.022/0.005/0.06 0.99007; 0.034/0.005/0.06
0.99010; 0.028/0.002/0.06 0.99017; 0.028/0.008/0.06 0.99015;
0.028/0.005/0.07 0.99002; 0.028/0.005/0.05 0.99000. Seeds 13-18 baseline
0.98955/0.99035/0.98974/0.99015/0.98919/0.99055 (0.98992), new
0.98958/0.99041/0.98993/0.99029/0.98921/0.99062 (0.99001); higher on all
12 seeds. Seed 7 sex u 4.73% -> 4.48% (4.43% real), agreement/sex close
5.59% -> 4.87% (4.91%). Also seen: 80% of real 7-digit phones (2.2% of
2016 phones) belong to 2016-only voters, mostly born before 1970, and
2016-only voters give a phone 31-36% vs 42% for those in both; the
7-digit format alone moves under 0.3% of pairs. Next candidates: 2016-only
voters giving a phone less often, surname concentration, birth_decade
1990s excess.

## 2026-12-01: phones given more often on forms after 2016 (discarded)

Real dev pairs at the same normalized street with a phone in only one
snapshot gained it far more often than they lost it: current has it and
2016 not 4111 times, the reverse 906 (of 51378 same-street pairs). The
generated per-registration phone draw (missing 0.4) is symmetric. Tried
`recent_missing` for phone: the per-registration draw (keyed on the last
move or yearly `reregister` update) uses that rate for registrations
after the first snapshot year. A phone draw changes the main rng stream
(a missing phone skips the per-record typo draw), so every variant
reshuffles the dataset; compared on six-seed means. Dev realism seeds
7-12 baseline mean 0.99021; missing/recent/withheld 0.4/0.3/0.29 0.98973,
0.45/0.3/0.29 0.98956, 0.5/0.3/0.29 0.98911, 0.42/0.32/0.29 about
0.98984, 0.45/0.25/0.29 0.98970, 0.4/0.3/0.33 0.98996, 0.4/0.3/0.36
0.98848, 0.4/0.35/0.31 0.98968, 0.4/0.35/0.29 0.99016 (noise),
0.43/0.33/0.29 0.98976. At 0.4/0.3 agreement/phone fell 0.0248 -> 0.0057
but missing/phone rose 0.0020 -> 0.0310 (seed 7 records missing 59.3% ->
56.1%, real 59.1%): generated single records are nearly all current-only
and take the recent rate, while real singles are 39% 2016-only voters who
miss phone 67%. Raising the pre-2016 rate or the withheld rate to restore
the overall rate gives back the pair agreement. Blocked by the same
single/pair snapshot mix as the purged-voter entries. Next candidates:
current-only voters as late registrants with snapshot presence not set by
record_count, then retry this; surname concentration.
