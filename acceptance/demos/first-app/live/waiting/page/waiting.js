// One question, GET /loans/:book/live, and an answer that goes on: each thing it says is another line.
const book = location.pathname.split("/").pop();
document.querySelector("h1").textContent = book[0].toUpperCase() + book.slice(1);

const says = ({ to, weeks }) => (!to ? "It's back. Come and get it." : weeks ? `${to} has it, for ${weeks} weeks` : `${to} has it`);

new EventSource(`${location.pathname}/live`).onmessage = ({ data }) => {
  document.querySelector("ol").append(Object.assign(document.createElement("li"), { textContent: says(JSON.parse(data)) }));
};
