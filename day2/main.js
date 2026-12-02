const { count } = require("node:console");
const fs = require("node:fs");


const data = fs.readFileSync("input.txt", "utf8");

const colors = "roygbv";
const dists = new Map();
const counts = new Map([...colors].map(c => [c, 0]));
let i = 0;
for (const color of colors) {
    dists.set(color, new Map([1, 2, 3, 4, 5, 6].map(x => [colors[(x + i) % 6], x])))
    i++;
}

let dist1 = 0;
for (const c of data) {
    dist1 += dists.get(colors[dist1 % 6]).get(c);
    counts.set(c, counts.get(c) + 1)
}

console.log(`Part one answer: ${dist1}`)

const greedyData = []
for (let j = 0; j < colors.length; j++) {
    const c = colors[(colors.length - j) % colors.length];
    greedyData.push(c.repeat(counts.get(c)))
}

let dist2 = 0;
for (const c of greedyData.join("")) {
    dist2 += dists.get(colors[dist2 % 6]).get(c);
}

console.log(`Part two answer: ${dist2}`)