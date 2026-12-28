# Mission control

A third application, which watches the other two. It shows how things go for the people a shop and
two distribution centers are there for, customers and team members, what the teams are trying to make
that better, and what all of it rests on. And it is where they do something about it.

appd has no dashboard in it. This is an application like any other: its own components, its own
people, perhaps another region. It shares no component with what it watches.

```sh
mise run serve           # a host
mise run provider        # what stands in for the shop's payment provider and its carrier
mise run shop            # Hartwell
mise run distribution    # Distribution
mise run mission         # this, let in at both; it says where to open it and what to try
```

People to look at, so that its numbers move:

```sh
node examples/mission/shoppers.mjs --people 300 --until-the-door     # they shop at Hartwell, and pay by card
node examples/mission/shift.mjs --trucks 8                           # a shift in Columbus: trucks come in, orders leave
```

And to see a building lose its line:

```sh
mise run server                                       # the edge server of the store on Mission Street
node examples/mission/machines.mjs                    # and three each in Reno and Columbus, in containers
node examples/mission/machines.mjs columbus --off     # three minutes later every screen says it
node examples/mission/machines.mjs columbus --lose    # with no line, one of its three loses its power
```

## Three layers, held apart

| Layer | What it is | Whose | How often |
|---|---|---|---|
| Business | What the company wants for people: customers get what they came for, team members have a good shift. Profit is there too, last: it follows from the others | Leaders | A month, a quarter |
| Product | What one team can move by itself, and which of those it is meant to move | Each team its own | A week |
| Technical | What a service promises, and how much may still go wrong in 28 days before the promise is broken | Whoever is on call | Now |

Each has a screen of its own, and each outcome a page, from which one goes up to what it is for and
down to what it rests on. The first screen is about people. Money is not on it, and neither is a
release: that somebody tries something is no failure because it costs something at first.

**A trial** has a length and a limit that were agreed before it began. Until the last day it says what
it does for customers and for team members, beside those who have not got it, and what nobody can know
yet. It ends by itself only when it is past its limit, also while nobody looks. A release that no team
said anything about is shown as well, and says that nobody did.

**A promise** calls somebody when an hour uses up what two hundredths of the 28 days are for, and the
latest answers are as bad. When it is a new version that does it, it is named, and whoever is on call
takes it back from there, whichever team's it is.

**Needs you** is what waits for whoever is looking, what others are on, and what was decided. Everybody
sees all of it; the buttons are only there for those whose it is to decide.

## What is real and what is not

What is counted (orders, picks, pallets), measured (how long answers took) and decided is real: it is
what the two applications did. **Two things are sample data**, and the screens say so: the business
outcomes, which a company would have to ask people for, and everything said of the time before
anything was heard (`before` in the composition).

## How it is made

| Component | Installed as | What it is |
|---|---|---|
| `outcomes` | `outcomes` | The screens that hold it together. It knows no application, no team and no outcome: whatever registers with it is on them |
| `watched` | `hartwell`, `distribution` | One application that is watched. It is asked once for everything here that is about it |
| `business-outcome` | `what-they-came-for`, ... | One aim of the leaders |
| `product-outcome` | `finish-order`, ... | One team's outcome: what is counted, out of how many |
| `promise` | `checkout-in-time`, ... | One promise of a service, and its budget |
| `trial` | `no-rush-first`, `say-when-ready` | Something some people have, for a while |
| `value-stream` | `order-to-door` | How many are left at each step, through all the teams and both sides |
| `decisions`, `member` | `shipping-decides`, `in-shipping-team`, ... | The buttons, and for whom: a component that is not there for anybody else |

A team adds an outcome by installing one of these under a name of its own, in the composition. Nobody
at mission control has to do anything, and none of them knows another. What they share is
`pieces/`, a library.

Its letters are B612, made for the screens of an airliner's cockpit, under the SIL Open Font License
(`web/fonts/OFL.txt`). They are among its own files, so that they are there with no connection too.

## What has to hold

| | How appd does it |
|---|---|
| What a release does shows in another team's numbers, and is laid at the right version | What is counted and measured knows which side of every split component the person had ([ADR 76](../../docs/adrs/0076-what-is-counted-is-counted-once-and-knows-what-was-split.md), [82](../../docs/adrs/0082-how-long-an-answer-took-is-measured-by-whoever-gave-it.md)) |
| A retry, a crash or a device that reports hours later changes no number | It is counted in the same write as the change it is about, once |
| Mission control holds no key to the shop | The shop's operator lets one component in, to look at this and steer that ([ADR 77](../../docs/adrs/0077-an-application-lets-a-component-of-another-steer-it.md)). No code comes in that way |
| A trial ends though nobody looks | What is run every minute ([ADR 78](../../docs/adrs/0078-a-component-says-what-of-it-is-run-every-so-often.md)) |
| A press is done once, though its answer was lost | The shop writes down what it did, under the name it was asked under |
| No signal | The last numbers are there and say how old they are. There are no buttons, and no press is kept for later |
| A building loses its line | The operator lets mission control see when the machines of a scope were last heard ([ADR 86](../../docs/adrs/0086-an-application-may-let-another-see-whether-its-machines-are-heard.md)). What waits on them is not known until they are back |
| The shop does not answer | Mission control stands, says so, and shows what it last heard |
| A region goes down as somebody presses | Both applications go on from the other region, and every order people were told of is counted |

`acceptance/features/examples/mission/mission.feature` holds each of them.

## What it does not do

- What can be offered to some people first is a component nothing else is plugged into: a way of
  sending an order, and not the payments every checkout calls.
- Nobody is called on a phone. What waits for somebody is on their screen.
