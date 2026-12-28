# ADR 145: The videos have an address of their own, on a plan that never costs more

Status: accepted, supersedes that the videos are behind the website's address in ADR 142

**In the context of** a public website with a film of 66 MB on its front page,
**facing** that whoever wants to can fetch it a million times, and that AWS charges for each time,
**we decided for** a CloudFront distribution of the videos' own at `videos.appd.nimbusxr.us`, on CloudFront's Free plan, with a limit on how often one address may ask,
**and neglected** the website's address for both, a limit alone, smaller files, and a video service of somebody else,
**to achieve** that nobody can run up a bill with them, whatever they fetch,
**accepting** that the site's pages take their videos from a second address of ours, and that they may come more slowly where far more than the plan has in it is fetched for months,
**because** a plan with no price for more is the only one of these that has an end.

## Detail

- **What the plan has in it**: 100 GB and a million requests a month. [What goes beyond is not charged](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/flat-rate-pricing-plan.html), and what the limit turns away is not counted.
- **The website is not on it.** Its router keeps the pages that moved in a KeyValueStore, and its headers are its own; the Free plan has neither. All its files together are 7 MB. An alert says when both together cost more than a few dollars.
- **Files that are smaller were tried.** The film in AV1 is a third smaller, and a little worse where there is cloth. A play costs nothing here, so it stayed as it was.
- **More caching saves nothing.** AWS charges for what it sends to a visitor, whether it was in its cache or not, and whoever means harm keeps no copy.
- **A new recording has a new address**: what comes after its `?` is in `docs/src/videos.json`. Nobody can take back what a browser has kept, and one showed a recording with a cut in its narration for as long as it was told that it may.
- **The captions stay at the website's address** (`/videos/*.vtt`, a kilobyte each). A browser reads captions from another address only where that one says it may, and a page that asks for that plays nothing at all where the word is missing: at
  one of CloudFront's places it was, when we tried.
