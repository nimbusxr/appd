# ADR 142: The website and its videos are two buckets behind one address

Status: accepted; that the videos are behind the same address is superseded by ADR 145

**In the context of** a website that is built from `main`, and videos in it that are made by hand, with a phone and a voice, and are a hundred times as large as a page,
**facing** agents that read these pages and ask for Markdown first, pages that move, and files that no build can make again,
**we decided for** an S3 bucket behind CloudFront at `appd.nimbusxr.us`, as axx and stormbreaker have it, and a second bucket for `/videos/*` at the same address,
**and neglected** GitHub Pages, videos in Git LFS, the videos in the site's own bucket, and a video service of somebody else,
**to achieve** that a page answers in the form that is asked for, that putting the site there never touches a video, and that the site loads nothing from another host,
**accepting** that what stands at AWS is not in this repository, and that a video is uploaded by whoever made it and may,
**because** the site is put there again with every change, and a video is not.

## Detail

- **A page's address answers in the form the request prefers.** A browser gets the page, and who ranks `text/markdown` first gets its Markdown. `docs/cloudfront/router.js` chooses, and sends a 301 for a page that moved, out of a
  KeyValueStore which the deploy keeps.
- **The workflow `docs` puts the site there** (`docs/scripts/deploy.sh`), with no key of AWS's stored anywhere: the job's own token is exchanged for an hour's credentials of a role that trusts the runs of this repository's `main` and may write
  the site's bucket, its router and its cache. It may not touch the videos.
- **Nobody reads a bucket but CloudFront.** Both are private, and are read by our distributions only. They refuse whoever asks without encryption, and what was replaced or deleted there can be had back for 30 days.
- **Where it goes is said by variables of the repository**: `DOCS_ROLE`, `DOCS_BUCKET`, `DOCS_DISTRIBUTION`, `DOCS_ROUTER` and `DOCS_MOVED`. `DOCS_ROLE` and `DOCS_MOVED` are secrets, because the number of the AWS account is in them and everybody can read what a run says. Where they are missing, in a fork, the site is built and put nowhere.
- **A video keeps its name when it is made again.** A copy at the edge counts for a day, so whoever replaces one has it forgotten there (`docs/README.md` has the commands).
- GitHub Pages serve one file for each address, whoever asks. Git LFS would have everybody who clones fetch videos, or see none, and counts what is downloaded.
