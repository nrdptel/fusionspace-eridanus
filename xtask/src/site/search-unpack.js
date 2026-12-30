// Unpacks the site's search index in the reader's browser (#1522): `packed`, as
// `xtask/src/site/packed.rs` writes it, back into the object mdBook's script loads. The build puts
// this function at the head of `searchindex.js`, without its comments, and the search check holds
// what it returns to the index the build packed.
function unpack(packed) {
  // Numbers, one after another in a text: digits 0 to 59 end a number, 60 to 89 carry on to the
  // next digit, the smallest first, each worth 30 times the one before.
  const value = new Uint8Array(128);
  for (let i = 0; i < packed.digits.length; i++) value[packed.digits.charCodeAt(i)] = i;
  const numbers = (text) => {
    let at = 0;
    return {
      more: () => at < text.length,
      next: () => {
        let sum = 0, worth = 1, digit;
        while ((digit = value[text.charCodeAt(at++)]) >= 60) { sum += digit * worth; worth *= 30; }
        return sum + digit * worth;
      },
    };
  };

  // Each section's text: its words by their places in the list of all words, from 1, and 0 for the
  // end of a line.
  const words = packed.words.split(' ');
  const docs = {}, docInfo = {};
  packed.texts.split(' ').forEach((text, i) => {
    const lines = [[]], read = numbers(text);
    while (read.more()) {
      const place = read.next();
      if (place === 0) lines.push([]);
      else lines[lines.length - 1].push(words[place - 1]);
    }
    const title = packed.titles[i];
    docs[i] = { body: lines.map((line) => line.join(' ')).join('\n'), breadcrumbs: packed.crumbs[i], id: String(i), title: title };
    docInfo[i] = { body: 0, breadcrumbs: 0, title: 0 };
  });

  // Each field's stems, sorted: how many letters one shares with the stem before it, as a digit,
  // then the rest of it. And where each is used: the number of sections, then for each the step
  // from the section before, doubled, and one more where it is used more than once, whose count
  // less two follows. A stem's weight in a section is the square root of its count there, to six
  // digits. The tree they go in has a node a letter. A search only reads the tree, so the nodes no
  // stem ends at share one empty list, and equal weights one object: 19 MB in Chrome, not 25.
  const index = {}, weights = [], none = {};
  for (const field of packed.index.fields) {
    const read = numbers(packed.uses[field]);
    const root = { df: 0, docs: none }, path = [root];
    for (const stem of packed.stems[field].split(' ')) {
      let depth = value[stem.charCodeAt(0)], node = path[depth];
      for (const letter of stem.slice(1)) path[++depth] = node = node[letter] = { df: 0, docs: none };
      node.df = read.next();
      // Keep both lines. Chrome gives an object with numbers for keys an array as long as the
      // largest, for each stem: 66 MB in all. One that has held a far number is a sparse table.
      const docs = node.docs = { 999999: 0 };
      delete docs[999999];
      let section = -1;
      for (let i = 0; i < node.df; i++) {
        const step = read.next();
        section += 1 + (step >> 1);
        const count = step % 2 ? read.next() + 2 : 1;
        if (!weights[count]) weights[count] = { tf: Number(Math.sqrt(count).toPrecision(6)) };
        docs[section] = weights[count];
        docInfo[section][field] += count;
      }
    }
    index[field] = { root: root };
  }
  const store = { docInfo: docInfo, docs: docs, length: packed.titles.length, save: packed.save };
  return Object.assign(packed.rest, { index: Object.assign(packed.index, { documentStore: store, index: index }) });
}
