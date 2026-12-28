// One question, GET /loans/:book/live, and an answer that goes on: each thing it says is another line.
const book = location.pathname.split("/").pop();
document.querySelector("h1").textContent = book;

const says = ({ to, tried, reminded }) => (!to ? "On the shelf" : reminded ? `The letter to ${to} is written` : tried ? `Time is over. Letter to ${to}: failed, try ${tried}` : `${to} has it`);

new EventSource(`${location.pathname}/live`).onmessage = ({ data }) => {
  document.querySelector("ol").append(Object.assign(document.createElement("li"), { textContent: says(JSON.parse(data)) }));
};
