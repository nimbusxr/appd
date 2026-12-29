## What & why

<!-- One or two sentences. Link the issue: "Fixes #123". -->

## Checklist

- [ ] Each commit is a conventional one (`feat(sdk-go): …`, `fix: …`, `docs: …`): they are merged by rebase, as they are
- [ ] `mise run test` passes, and the scenarios of what this touches do
- [ ] It says what happens with no connection, or has nothing to do with it
- [ ] No change to what others build on (manifests, compositions, schema, SDKs, the command, what is stored), **or** a decision record is included
- [ ] Commits are signed off (`git commit -s`, DCO)
- [ ] AI-assisted (a human reviewed every line)
