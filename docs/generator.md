# Generator (`test-gen`)

Households of people with timelines (moves, marriages, phone changes) are
observed by sources, each with its own fields, formats, time window,
missing rates, and noise rates. Profiles live in `configs/gen/`. Names come
from census and SSA tables in `crates/test-gen/data/`. Changing generated
output requires bumping `GENERATOR_VERSION`.

A source with `min_age` only observes people at or above that age within
its time window; the registry uses 17, matching NC preregistration.

A source with `snapshots` observes people only in the first and last year
of its window: a person's first record comes from the last snapshot and
their second from the first, so each has at most one record per snapshot.
Each further record is a duplicate registration in the first snapshot with
the source's `duplicate` probability, and is dropped otherwise. The
registry uses this for its 2016 and 2025 extracts, with 0.25: NC's 2016
extract carries some voters twice, today's never does.

A snapshot source's name typos are drawn once per person and source: a
misspelled first or last name stays misspelled in every snapshot, as both
extracts come from the same registration record. The birth date is
carried the same way, and its typo replaces a month or day digit while
keeping a valid date, as the registry stores a date, not free text. A
source's `year_misread` share of those typos instead misreads the year:
three in four by 2 years plus a run of halves up to 9, the rest by a
decade slip of 10 to 50. The registry uses 0.25: real NC pairs that
differ by 2+ years mostly differ by 2 or 3, or by whole decades, and never
in the century. Other fields are typed
anew per record, since addresses and phones are rekeyed on each update.
A source's `rekeyed` rate, drawn once per person and source, re-enters
the name and birth date in the last snapshot with fresh typos, so a 2016
misspelling is corrected or a new one appears. The registry uses 0.2: real
NC pairs differ by a spelling or a birth year about 0.3% of the time
whether or not the voter moved.
A source with `validated_address` never mistypes city or zip, as the
registry checks addresses against county street files. The registry sets
it: real NC pairs at the same street almost never differ in city or zip.
A source with `validated_phone` keys the phone once per registration: its
typo is drawn per person, source, and registration year, and replaces one
digit, as the registry stores ten digits. The typo stays until the voter
re-registers. The registry sets it: real NC pairs at the same street
almost never differ by a digit, and phones never gain or lose one.
A source with `aged_snapshots` publishes age as of the next New Year in
every snapshot but the last, and the birth year is read back from it, so
a voter born on January 1 appears a year older. The registry sets it: NC's
2016 extract carries age, not birth date.
A source's `undated` rate, drawn once per person and source, records a
birth date of January 1, 1900 in the earlier snapshots of a voter who is
gone from the last one, the placeholder for a legacy registration with no
birth date. The registry uses 0.1: 1.8% of real NC voters seen only in
2016 are aged 116 (birth year 1899), against 0.06% of those still
registered. Its `undated_living` rate, per person and source and times
the square of the legacy gradient (doubling every five years born before
1945), places the same placeholder in the earlier snapshots of a voter
still registered at the end, and `undated_kept` keeps it in the last
snapshot too. The registry uses 0.004 and 0.4, with `undated` lowered to
0.08: real NC pairs carry it in 2016 0.056% of the time, two in five
still undated today, the rest since filled in.
A source's `year_only` rate, drawn once per person and source and doubled
for every ten years born before 1945, records a birth date of January 1 of
the right year, as a registration keyed from a record holding only the
birth year would. With `aged_snapshots` such a voter appears a year older
in 2016. The registry uses 0.0035: real NC pairs differ by one birth year
0.24-0.38% of the time for births from 1950, 0.65% in the 1940s, 1.0% in
the 1930s and 2.1% in the 1920s.

A source's `withheld` rates are drawn once per person and source: a person
who withholds a field never has it in that source's records, on top of the
per-record `missing` rate. The registry withholds phone for 29% of voters.
It withholds the generational suffix for 10% of voters and drops it from
another 10% of records, so a JR or SR mostly appears in both snapshots.
It drops the middle name from only 1.25% of records: a voter without a
middle name on file mostly has none in either snapshot.

A snapshot source records the phone given at the voter's last
registration update: a move, or an update without one at the source's
yearly `reregister` rate. Both the number and whether it was left blank
(the per-record `missing` rate, 40% in the registry) stay the same between
snapshots unless the voter updated in between, so NC pairs at the same
street keep their phone, while movers change it more often than not.
People change phone numbers at 10% a year (`phone_change_rate`). The
registry uses `reregister` 0.08.

A source's `unknown` map gives the code it writes for a missing field
instead of leaving it blank. The registry writes sex `U`, as NC voters may
decline to state it: withheld by 0.5% of voters, and otherwise left blank
on the registration form. A snapshot source's `recent_missing` rates key a
field's missing draw once per registration, the later of the household's
last move and the voter reaching `min_age`, using that rate for forms
filed after the first snapshot year and the `missing` rate before. The
registry leaves sex blank on 2.8% of forms before 2016 and 6% after, so a
voter's sex turns `U` mostly when they move: real NC 2016 records are `U`
0.5-3%, current records of voters new since 2016 10-16%.

A source's `middle_initial` rate is also drawn once per person and source:
those people have only their middle initial on file in that source. The
registry uses 4%, since some voters write just an initial on the form.

A source's `legacy_initial` rate, drawn once per person and source and
scaled by birth year (1.44 for 1915, 1.0 for 1935, 0.6 for 1965, 0.4 for
1975, 0.08 for 1985, none from 1995), also leaves only the middle initial
on file: older registrations kept just the initial. In a snapshot source,
`initial_completed` of those people have the full middle name in the last
snapshot, as the record was later completed. The registry uses 0.25 and
0.35, matching NC 2016 records (22% initials for 1940s births, 4% for the
1980s) against current ones (10% and 2%).

The `first_initial` noise rate is the chance a record has only the first
initial, defaulting to a quarter of `initial`. The registry almost never
abbreviates the first name (0.01%), but writes a nickname from the table
in 1.5% of records (JIM for JAMES), as a voter fills in the name they go by.

A source's `first_initial` rate, drawn once per person and source and
doubled for every ten years of birth before 1945 (halved after), leaves
only the first initial on file, as for people who go by their middle name
(J MARK PAGE). In a snapshot source the `initial_completed` draw also
gives those people the full first name in the last snapshot. The registry
uses 0.3%, matching NC records (0.8% of pairs for 1920s births, 0.17% for
the 1940s, 0.01% for the 1980s).

A source's `maiden_middle` rate is drawn per person and registration: a
person whose surname changed at marriage has their birth surname as middle
name in that record. In a snapshot source the draw is kept until the
registration is updated (a move or a re-registration), so the middle name
on file only changes with a new registration form. The registry uses 80%,
as NC women often register their maiden name as a middle name.

A source's `maiden_appended` rate is drawn once per person and source: when
such a person writes their birth surname as middle name, they keep their
given middle name before it (NICOLE HATCH). The registry uses 10%.

A snapshot source's `removed` rate is drawn once per person and source:
those people's last-snapshot record is a removed registration, with street
`REMOVED` and no phone, email, city, state, or zip. NC voter files redact
the address of voters removed from the rolls and never leave it blank
otherwise. The registry uses 0, as its removals come from deaths and
moves out of state.

A snapshot source's `moved_away` rate is drawn once per person and source:
those whose last-snapshot address is in another state than their
first-snapshot address get a removed registration in the last snapshot,
as a state registry cancels voters who register elsewhere and never
records an out-of-state address. The registry uses 1, which gives young
voters, who move most, their real share of removals.

The registry never leaves first name, last name, or birth date blank, as
NC registration requires them.

Household heads are 22 to 115 years old at the end year. Each person born
before the start year survives to it with the probability the same
Gompertz hazard gives, so old cohorts are thinned; those who did not are
seen only if they linger on a snapshot source's rolls. From the start
year each person dies by a Gompertz hazard exp(-10.2 + 0.09 age) per
year, and no source observes anyone in or after their year of death: a
snapshot source keeps their first-snapshot record and drops the last one.

A snapshot source's `lingering` rate is drawn once per person and source:
those who died before the first snapshot still appear in it, as dead
voters stay on the rolls until purged. The registry uses 0.3, which gives
NC's 2016 extract its share of voters born in the 1900s and 1910s.

A snapshot source's `deceased_removed` rate is drawn once per person and
source: those who die between the snapshots, adult and alive at the first,
keep a removed registration in the last one, as the rolls mark dead voters
removed rather than delete them. The registry uses 0.7. A voter
who dies between the snapshots was on the rolls at the first, so their
first record is in the first snapshot and the removed one is a second
record; a removed registration never stands alone.

A household head has a partner 50% of the time (`partner_rate`), about
the share of NC households that are married or cohabiting couples.

A household without a partner has a female head 65% of the time
(`single_head_female_rate`), since single parents are mostly mothers and
people living alone in old age are mostly widows. Partnered heads are
either sex at even odds.

A household without a partner has an unrelated housemate 30% of the time
(`roommate_rate`): an adult of either sex within eight years of the head's
age, with their own surname, who moves with the household. Each housemate
is followed by another 30% of the time (`extra_roommate_rate`), so shared
houses of three or more unrelated adults appear. These stand for
roommates and unmarried couples, who make a third of real shared addresses
carry all different surnames.

A female partner who takes the head's surname at marriage combines it
with her birth surname 12% of the time (`compound_surname_rate`): birth
surname first two times in three, joined by a hyphen 55% of the time and
a space otherwise (FOGLEMAN-DIXON, BRUNER RIMMER). Such a woman never
writes her birth surname as middle name, since it is already in her
surname.

The number of children in a household is Poisson with mean 0.9
(`children_mean`), born 20 to 45 years after the head. Few households
hold four or more children, as a geometric count would give, so real
addresses with five or more voters stay rare.

Each child carries the surname of another parent 10% of the time
(`other_parent_rate`): stepchildren, children of a single parent who
carry the absent parent's name, and grandchildren. Such children in one
household share that one surname, so real families of three or more
with mixed surnames appear.

Any man carries a generational suffix 12% of the time (`suffix_rate`),
drawn as Jr 64%, III 14%, Sr 12%, II 8%, IV 2%, the shares in NC voter
files, whether or not his father is in the data. A junior child in the
household still copies the head's names and takes Jr.

First names come from the SSA top 1000 per sex and birth decade. Those
lists miss 4% to 30% of births, the most for girls born since 1970; a `*`
row in `first_names.txt` carries that uncovered share, and a draw that
lands on it takes a name from `rare_first_names.txt`, the full SSA list's
names of that sex and decade outside the top 1000, weighted by births.
Names under 1000 births in the decade are thinned: each is kept with
probability births/1000 at weight 1000, which keeps the tail's mass and
spread at a twentieth of the size. These are the long, rare, and
inventively spelled names (Krystin, Demetrious) real records carry.

People born before the 1980s applied for a Social Security card
themselves, often under the clipped name they went by, so the SSA
counts for those decades hold Mike, Bill, Jim, and Tom several times as
often as legal records do. For births before 1980, `clipped_name_rate`
(70%) of each clipped name's weight in `clipped_names.txt` moves to its
formal name (Michael, William). Diminutives such as Jimmy and Billy are
real given names and stay.

Middle names are drawn from the first name table, except that a
`filler_middle_rate` share (30%) come from `middle_names.txt`, the short
names Americans favor as middle names (Ann, Marie, Lynn, Lee, Wayne, Ray)
and rarely give as first names, including the three-letter Southern
fillers for women (Rae, Joy, Lyn, Fay, Dee). Some people get two middle names (Ann
Marie, Robert Lawrence): `double_middle_rate` (1%) for women, a fifth of
it for men, plus one percentage point for every 15 years of birth after
1965, so about 3% of people born in the 1990s have two.

Surnames come from the Census 2000 top 20000, each weighted by its count
times its per-race shares reweighted from the US surname mix (white 67%,
black 14%, Hispanic 14%, Asian 3%) to NC voters (72%, 22%, 2.5%, 1%), so
Smith, Williams, and Jones are more common and Garcia or Nguyen rarer than
nationally. The reweighted mass of the rest of the Census list (16% of
people) goes to rare surnames, drawn uniformly from ranks 20001 to 40000.
People outside the published list (under 100 bearers each, about 10%
nationally) are left out: most are compounds, which marriage builds, or
Hispanic and Asian names, which are rare among NC voters.

Addresses come from `cities.txt`, a hand-written table of about 1150 US
cities and towns with rough populations and 3-digit zip prefixes: about 300
cities, then small towns weighted by the people who use them as a mailing
address, capped at 35000 so each owns one zip. Households start in a city drawn by population. A move stays in
the same city 35% of the time; otherwise it goes to another town, 65% of
the time one sharing the zip prefix, and otherwise one in the same state 84%
of the time, so about 19% of moves go to a distant town in the state and
about 4% cross a state line.

Each city owns a block of consecutive zips under its prefix, one per 35000
people, and an address draws one of them. A move within the same city keeps
the old zip 40% of the time, since most in-town moves are to a nearby
street.

An address is an apartment unit at the population `unit_rate`. Households
in a unit are mostly renters and move each year at `unit_move_rate`
instead of `move_rate`, so few voters keep the same apartment between
snapshots. A snapshot source's `bare_unit` rate, drawn per record, writes
the unit without a designator (`12 MAPLE ST 4`, not `#4`) in every snapshot
but the last. The registry uses 1.0: NC's 2016 extract writes units bare,
the current file with `#`.

A household not in a unit also moves each year at `street_move_rate` to
another house on its own road: same street, city, and zip, a house number
1 to 600 away on a log scale, keeping its landline. Real registry pairs
change only the house number 1.2% of the time, mostly by under 50.

A street in a city carries a directional at the population
`directional_rate`, keyed by the street so every address on it agrees:
a prefix (`N MAIN ST`) 63% of the time, otherwise a suffix that may be a
quadrant (`MAIN ST SW`). A snapshot source's `directional_dropped` rate,
drawn per address, omits the directional in every snapshot but the last,
as a registry's address standardization changes between extracts. The
registry uses 0.045, the share of real same-address pairs whose
directional differs.

People who use the household landline report its number, which changes
only when the household moves to another city: local number portability
keeps a landline number within its area. Real registry movers with a
phone in both snapshots keep it about 39% of the time at every age.
