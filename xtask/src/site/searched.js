// The search check's two reads in the page (`searched.rs`), a function each.
({
  // Loads the site's `searchindex.js` as mdBook's script does, and says where what it leaves on
  // `window.search` differs from the index the build packed, or nothing.
  same: async () => {
    const plain = await (await fetch('/__check/pages.json')).json();
    window.search = {};
    await new Promise((loaded, failed) => {
      const script = document.createElement('script');
      script.src = '/searchindex.js';
      script.onload = loaded;
      script.onerror = () => failed(new Error('searchindex.js did not load'));
      document.head.append(script);
    });
    const short = (value, from) => String(JSON.stringify(value)).slice(from, from + 60);
    const differs = (a, b, at) => {
      if (a === b) return '';
      if (Object(a) !== a || Object(b) !== b || Array.isArray(a) !== Array.isArray(b)) {
        // From a little before where they part, as a section's text runs to pages.
        const texts = [a, b].map((value) => String(JSON.stringify(value)));
        const parts = [...texts[0]].findIndex((_, i) => texts[0][i] !== texts[1][i]);
        const from = Math.max(0, parts - 20);
        return at + ' was packed from ' + short(a, from) + ' and unpacks to ' + short(b, from);
      }
      for (const key of Object.keys(a)) {
        const found = differs(a[key], b[key], at + '/' + key);
        if (found) return found;
      }
      const added = Object.keys(b).find((key) => !Object.hasOwn(a, key));
      return added === undefined ? '' : at + '/' + added + ' is not in the index that was packed';
    };
    const found = differs(plain, window.search, '');
    if (found) return found;
    // The comparison must see one text, one weight and one address changed, and one node added.
    const index = plain.index, doc = index.documentStore.docs[0], titles = index.index.title.root;
    const letter = Object.keys(titles).find((key) => key.length === 1);
    let stem = index.index.body.root;
    while (!Object.keys(stem.docs).length) stem = stem[Object.keys(stem).find((key) => key.length === 1)];
    const use = stem.docs[Object.keys(stem.docs)[0]];
    for (const change of [
      () => { doc.body += '.'; return () => { doc.body = doc.body.slice(0, -1); }; },
      () => { const was = use.tf; use.tf += 1; return () => { use.tf = was; }; },
      () => { plain.doc_urls[0] += '#'; return () => { plain.doc_urls[0] = plain.doc_urls[0].slice(0, -1); }; },
      () => { delete titles[letter]; return () => {}; },
    ]) {
      const undo = change();
      if (!differs(plain, window.search, '')) return 'the search check is broken: it missed ' + change;
      undo();
    }
    return '';
  },

  // Opens the search as its button does, types `words` and gives how many sections the page lists
  // within 30 s.
  listed: async (words) => {
    document.getElementById('mdbook-search-toggle').click();
    const bar = document.getElementById('mdbook-searchbar');
    bar.value = words;
    bar.dispatchEvent(new KeyboardEvent('keyup'));
    const until = performance.now() + 30000;
    const list = document.getElementById('mdbook-searchresults');
    while (!list.children.length && performance.now() < until) {
      await new Promise((next) => setTimeout(next, 50));
    }
    return list.children.length;
  },
})
