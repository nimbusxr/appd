# ADR 94: A browser runs nothing that a component answers

Status: accepted

**In the context of** components that reach nothing but their host, and browsers that keep somebody's session for
every page at the application's address,
**facing** that a component may answer with a page, and that a browser ran the script in it as one of the
application's own: whoever opened a link to it handed over their session, whatever conditions the component was
held to,
**we decided for** telling a browser with every answer that there is nothing in it to run, at the one place where
each host sends its answers, unless the answer says otherwise, as only the files of a web app do; and for a
session that has to be said and is never sent along,
**and neglected** taking pages away from components (something to print is a page), looking through pages for
scripts (there is always one more way to write one), and an address of its own for each component (a name and
a certificate for every component of every application),
**to achieve** that a component is held in the browser as it is held by its host,
**accepting** that what a component answers with is text and pictures to a browser, that a web app is shown inside
no page of another address, and that no session can be kept in a cookie,
**because** whatever a browser runs at an address is the application there, whoever wrote it.

## Detail

- **It was tried** (`acceptance/features/appd/web/pages.feature`). A component answered with a receipt whose script
  replaced its heading by what the browser keeps: "Took key-ada-5d0c81f3". With that anybody is Ada, until she
  signs out. No component of ours did it, and nothing kept one from it: not the review of its WebAssembly, and
  not that its team may release only what is theirs.
- **The rule** is in `framework/core/src/browsers.rs`: `sandbox` and nothing beside it, so that the page is from nowhere, runs
  no script and sends no form; styles of its own, pictures of the application, and nothing from elsewhere. It
  goes with data and refusals too, and with `nosniff`, so that nothing is taken for something else than it says.
- **It is added at the exit**: `shown` in `framework/host/src/answers.ts` for the cloud, the management API and an edge server,
  `Response::shown` in `framework/edge/src/runtime.rs` for a device and a browser. What is added to a host one day has it
  as well, and has to say so if it needs something else.
- **Nor does a browser keep it.** One that is told nothing writes what it is answered on its disk. There it still was after somebody had left, and a page of the next person
  could have it from there (`fetch` with `force-cache`). So every answer says `no-store`, unless a component says for how long it may be kept (`cache`).
- **A web app** runs its own scripts: a team releases it as files, and an operator trusts the team (ADR 84). It is
  told only that no page of another address shows it, and that no address is told which screen somebody came
  from. A team that wants its page held to more says so in the page.
- **A node hands on** what was said with a page it had from the origin, and the browser's worker says it with the page
  it kept. Otherwise a web app opened there would be taken for a component's page, and stay empty.
- **A session is said**, in a header that only the application's own page can have a browser send. Until now a cookie
  was read as well. Nobody used it: but had an application kept its session in one, a form on any page could
  have put things in somebody's bag. It is not read any more. An application that wants its session where no
  script can read it cannot have that yet.
- **What this does not do.** A web app's own script can do what the person at the page can. And that nothing
  changes when a component is only asked for something (`GET`) is up to who writes it.
