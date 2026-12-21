'use strict';
// Shared by the native VS Code providers and the stdio language server.
// All public positions are zero-based UTF-16. Only the compiler uses scalars.
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL, fileURLToPath } = require('node:url');
const { snapshot, modules, completions, scalarColumn, utf16 } = require('./core');

const uri = file => pathToFileURL(file).href;
const words = 'fn uses let var if else while for in return true false struct test enum match import pub extern'.split(' ');
const builtins = ['Int', 'Bool', 'String', 'Float', 'List', 'Option', 'Result', 'Map',
    'Console', 'Clock', 'Env', 'FileRead', 'FileWrite', 'Network', 'Listen', 'Foreign',
    'print', 'input', 'len', 'assert_eq'];
const offset = (s, p) => {
    const rows = s.split('\n');
    if (!Number.isInteger(p.line) || !Number.isInteger(p.character) ||
        p.line >= rows.length || p.line < 0 || p.character < 0 || p.character > rows[p.line].length)
        throw new Error('Position outside document');
    return rows.slice(0, p.line).reduce((n, row) => n + row.length + 1, p.character);
};
function position(s, i) {
    const rows = s.slice(0, i).split('\n');
    return { line: rows.length - 1, character: rows.at(-1).length };
}
const range = (s, i, n) => ({ start: position(s, i), end: position(s, i + n) });
function mask(s) {
    return s.replace(/\/\/[^\n]*|"(?:\\.|[^"\\\n])*"?/g, part => part.replace(/[^\n]/g, ' '));
}
// Preserve only the root binding in a string interpolation. A doubled
// brace and the field following a dot are both literal for rename purposes.
function occurrences(source) {
    const strings = new Map();
    const code = source.replace(/\/\/[^\n]*|"(?:\\.|[^"\\\n])*"?/g, (text, index) => {
        let blank = ' '.repeat(text.length);
        if (text[0] === '"') {
            for (const match of text.matchAll(/\{\{|\}\}|\{([A-Za-z_]\w*)(?:\.\w+)*\}/g)) {
                if (!match[1]) continue;
                const offset = match.index + 1;
                strings.set(index + offset, { index, length: text.length });
                blank = blank.slice(0, offset) + match[1] + blank.slice(offset + match[1].length);
            }
        }
        return blank;
    });
    return { code, strings };
}
function wordAt(s, i, {code, strings} = occurrences(s)) {
    let start = i, end = i;
    while (start && /\w/.test(code[start - 1])) start--;
    while (end < code.length && /\w/.test(code[end])) end++;
    const name = code.slice(start, end);
    return /^[A-Za-z_]\w*$/.test(name) && !words.includes(name) ? { name, start, end, literal: strings.get(start) } : null;
}
function declarations(s) {
    const code = mask(s);
    return [...code.matchAll(/\b(pub\s+)?(fn|enum|struct)\s+([A-Za-z_]\w*)[^{;]*/g)].map(m => {
        const start = m.index + m[0].indexOf(m[3], (m[1]?.length || 0) + m[2].length);
        const signature = m[0].trim().replace(/\s+/g, ' ');
        const comments = s.slice(0, m.index).match(/(?:[ \t]*\/\/\/[^\n]*\n)+[ \t]*$/)?.[0] || '';
        return { start, name: m[3], public: !!m[1], kind: m[2], signature,
            docs: comments.trim().replace(/^[ \t]*\/\/\/ ?/gm, ''), brace: m.index + m[0].length };
    });
}
function splitArgs(source) {
    const args = [''];
    let depth = 0;
    for (const c of source) {
        if ('([<{'.includes(c)) depth++;
        if (')]>}'.includes(c)) depth = Math.max(0, depth - 1);
        if (c === ',' && !depth) args.push('');
        else args[args.length - 1] += c;
    }
    return args.map(x => x.trim());
}
function signature(source, at, candidates) {
    const prefix = mask(source.slice(0, at));
    let depth = 0;
    for (let i = prefix.length - 1; i >= 0; i--) {
        if (prefix[i] === ')') depth++;
        if (prefix[i] !== '(' || depth-- > 0) continue;
        const call = prefix.slice(0, i).match(/((?:\w+::)?\w+)(?:<[^()]*>)?\s*$/)?.[1];
        const d = candidates.find(d => d.key === call && d.kind === 'fn');
        if (!d) return null;
        const parameters = splitArgs(d.signature.slice(d.signature.indexOf('(') + 1, d.signature.lastIndexOf(')')))
            .filter(Boolean).map(label => ({ label }));
        const index = splitArgs(prefix.slice(i + 1)).length - 1;
        return { signatures: [{ label: d.signature, documentation: d.docs, parameters }],
            activeSignature: 0, activeParameter: Math.max(0, Math.min(index, parameters.length - 1)) };
    }
    return null;
}
function fixes(s, file, diagnostics) {
    const actions = [];
    for (const d of diagnostics) {
        const hint = d.message.match(/Declare '(uses [\w, ]+)' on (\w+)/);
        if (d.code !== 'E040' || !hint) continue;
        const fn = declarations(s).find(f => f.name === hint[2] && f.kind === 'fn');
        if (!fn || s[fn.brace] !== '{') continue;
        const before = s.slice(fn.start, fn.brace);
        const old = before.match(/(?:\buses\s+[\w,\s]+)?\s*$/);
        const edit = { range: range(s, fn.start + old.index, old[0].length), newText: ' ' + hint[1] + ' ' };
        actions.push({ title: 'Declare ' + hint[1], kind: 'quickfix', diagnostics: [d],
            edit: { changes: { [uri(file)]: [edit] } } });
    }
    return actions;
}
function literalHint(row) {
    const match=row.match(/^\s*(?:let|var)\s+(\w+)\s*=\s*("(?:\\.|[^"\\])*"|true|false|-?\d+(?:\.\d+)?)\s*(?:\/\/.*)?$/);
    if (!match) return;
    const val=match[2], type=val.startsWith('"')?'String':/true|false/.test(val)?'Bool':val.includes('.')?'Float':'Int';
    return {type,at:row.match(/^\s*(?:let|var)\s+\w+/)[0].length};
}
function hints(s,candidates,scope) {
    const out=[], code=mask(s);
    const start=scope?offset(s,scope.start):0,end=scope?offset(s,scope.end):s.length;
    const add=(i,label,kind)=>{if(i>=start&&i<=end)out.push({position:position(s,i),label,kind,paddingRight:kind===2});};
    let base=0;
    for (const row of s.split('\n')) {
        const hint=literalHint(row);
        if(hint)add(base+hint.at,': '+hint.type,1);
        base+=row.length+1;
    }
    for (const match of code.matchAll(/\b((?:\w+::)?\w+)\s*\(/g)){
        if (/\bfn\s*$/.test(code.slice(0,match.index))) continue;
        const decl=candidates.find(x=>x.kind==='fn'&&x.key===match[1]);
        if(!decl)continue;
        const names=splitArgs(decl.signature.slice(decl.signature.indexOf('(')+1,decl.signature.lastIndexOf(')')))
            .map(x=>x.split(':')[0].trim());
        let from=match.index+match[0].length, depth=0, n=0;
        for(let j=from;j<code.length && n<names.length;j++){
            if ('([{'.includes(code[j])) depth++;
            if (!depth && (code[j]===','||code[j]===')')) {
                const arg=s.slice(from,j),name=names[n++];
                if (name&&arg.trim()&&arg.trim()!==name) add(from+arg.search(/\S/),name+':',2);
                from=j+1;
                if(code[j]===')')break;
            }
            if (')]}'.includes(code[j]))depth--;
        }
    }
    return out;
}
function service({ binary, buffers, roots = [], signal }) {
    const read = file => buffers.get(file) ?? fs.readFileSync(file, 'utf8');
    const run = (file, args) => snapshot(binary, args, file, read(file), buffers, signal);
    const inside = (root, file) => {
        const relative = path.relative(root, file);
        return !relative.startsWith('..' + path.sep) && relative !== '..' && !path.isAbsolute(relative);
    };
    function files(file) {
        const root = roots.filter(r => inside(r, file)).sort((a,b) => b.length-a.length)[0] || path.dirname(file);
        const result = new Set([file, ...[...buffers.keys()].filter(f => inside(root, f))]);
        let count = 0;
        function walk(dir) {
            for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
                if (entry.name.startsWith('.') || ['target', 'node_modules', 'vendor'].includes(entry.name)) continue;
                if (++count > 20000) throw new Error('Open a smaller Krygo workspace for references');
                const item = path.join(dir, entry.name);
                if (entry.isDirectory()) walk(item);
                if (entry.isFile() && item.endsWith('.kg')) result.add(item);
            }
        }
        walk(root);
        return result;
    }
    // Keep completion available while parsing a half-written expression.
    function candidates(file, source) {
        const list = declarations(source).map(d => ({ ...d, key: d.name }));
        const dir = path.dirname(file);
        for (const [, module, alias] of mask(source).matchAll(/\bimport\s+(\w+(?:::\w+)*)(?:\s+as\s+(\w+))?/g)) {
            if (module.startsWith('std::')) continue;
            const parts = module.split('::');
            const local = path.join(dir, ...parts);
            const paths = [local + '.kg', path.join(local, 'lib.kg')];
            const manifest = path.join(dir, 'krygo.toml');
            if (fs.existsSync(manifest)) {
                const dep = fs.readFileSync(manifest, 'utf8').split('[dependencies]')[1]?.match(
                    new RegExp('^\\s*' + parts[0] + '\\s*=\\s*"([^"]+)"', 'm'))?.[1];
                if (dep && !dep.startsWith('git+')) paths.unshift(path.resolve(dir, dep, ...parts.slice(1),
                    parts.length === 1 ? 'lib.kg' : '') + (parts.length === 1 ? '' : '.kg'));
            }
            const other = paths.find(p => inside(dir,p) && (buffers.has(p) ||
                (fs.existsSync(p) && inside(fs.realpathSync(dir), fs.realpathSync(p)) && fs.statSync(p).isFile())));
            if (!other) continue;
            for (const d of declarations(read(other)).filter(d => d.public)) {
                list.push({ ...d, key: (alias || parts.at(-1)) + '::' + d.name });
                if (!alias) list.push({ ...d, key: d.name });
            }
        }
        return list;
    }
    async function resolve(file, s, word) {
        const p = position(s,word.start);
        const column = scalarColumn(s.split('\n')[p.line],p.character);
        const args = ['definition', file, String(p.line+1), String(column), '--stdin'];
        let dest;
        if (word.literal) {
            // Give the compiler a variable expression at the original scalar
            // column. The surrounding lexical scope remains exactly the same.
            const { index, length } = word.literal;
            const before = ' '.repeat(Array.from(s.slice(index,word.start)).length);
            const expression = s.slice(0,index) + before + word.name + ' ' + s.slice(index+length);
            dest = await snapshot(binary,args,file,expression,buffers,signal);
        } else {
            dest = await run(file,args);
        }
        if (dest) {
            const target = path.resolve(path.dirname(file),dest.file);
            const text = read(target);
            const line = dest.line-1;
            const index = offset(text, { line, character: utf16(text.split('\n')[line],dest.column) });
            return { file: target, index };
        }
        if (/\b(?:let|var|for)\s+$/.test(s.slice(0,word.start)) || /^\s*:/.test(s.slice(word.end)) ||
            declarations(s).some(d => d.start === word.start)) return { file, index: word.start };
        return null;
    }
    return async function request(method, params) {
        const file = fileURLToPath(params.textDocument.uri);
        const s = read(file);
        const i = params.position ? offset(s, params.position) : 0;
        const word = wordAt(s,i);
        if (method === 'inlayHint') return hints(s,candidates(file,s),params.range);
        if (method === 'codeAction') {
            const actions=fixes(s,file,params.context.diagnostics||[]);
            const selection=params.range?.start || params.position;
            if (!selection) return actions;
            const line=selection.line;
            const row=s.split('\n')[line];
            const start=offset(s,{line,character:0});
            const decl=mask(s).slice(start,start+row.length).match(/^(\s*)(let|var)\s+(\w+)\s*(?==|:)/);
            if (!decl) return actions;
            const proposed=[];
            if (decl[2]==='var') proposed.push(['Make '+decl[3]+' immutable',start+decl[1].length,3,'let']);
            const hint=literalHint(row);
            if (hint) proposed.push(['Add explicit '+hint.type+' type',start+hint.at,0,': '+hint.type]);
            for (const [title,at,n,newText] of proposed) {
                const changed=s.slice(0,at)+newText+s.slice(at+n);
                const report=await snapshot(binary,['check',file,'--json','--stdin'],file,changed,buffers,signal);
                if (report.ok) actions.push({title,kind:'refactor.rewrite',
                    edit:{changes:{[uri(file)]:[{range:range(s,at,n),newText}]}}});
            }
            return actions;
        }
        if (method === 'formatting') return [{ range: range(s,0,s.length), newText: await run(file,['fmt','--stdin']) }];
        if (method === 'documentSymbol') return declarations(s).map(d => ({ name:d.name,
            detail:d.signature,kind:({ fn:12, struct:23, enum:10 })[d.kind],
            range:range(s,d.start,d.brace-d.start),selectionRange:range(s,d.start,d.name.length) }));
        if (method === 'signatureHelp') return signature(s,i,candidates(file,s));
        if (method === 'completion') {
            const prefix = mask(s.slice(0,i));
            const qualifier = prefix.match(/\b(\w+)::\w*$/)?.[1];
            const items = new Map();
            for (const name of completions(s,prefix)) items.set(name,{ label:name,kind:qualifier==='std'?9:3 });
            for (const d of candidates(file,s)) {
                if (d.key !== (qualifier ? qualifier+'::' : '')+d.name) continue;
                items.set(d.name,{ label:d.name, detail:d.signature, documentation:d.docs, kind:d.kind==='fn'?3:22 });
            }
            if (!qualifier) {
                for (const name of [...words,...builtins]) items.set(name,{ label:name,kind:14 });
                const body = prefix.slice(prefix.lastIndexOf('fn '));
                for (const m of body.matchAll(/\b(?:let|var|for)\s+(\w+)|\b(\w+)\s*:(?!:)/g)){
                    const name=m[1]||m[2];
                    items.set(name,{label:name,kind:6});
                }
            }
            const moduleNames=new Set([...mask(s).matchAll(/\bimport\s+(\w+(?:::\w+)*)(?:\s+as\s+(\w+))?/g)]
                .map(m=>m[2]||m[1].split('::').at(-1)));
            const add=(owner,source,name,detail)=>{
                if (moduleNames.has(owner) || (qualifier && owner!==qualifier)) return;
                const label=qualifier?name:owner+'::'+name;
                if (!items.has(label)) items.set(label,{label,kind:3,detail:detail+' · import '+source,
                    additionalTextEdits:[{range:range(s,0,0),newText:'import '+source+'\n'}]});
            };
            for (const [owner,names] of Object.entries(modules))
                for (const name of names) add(owner,'std::'+owner,name,'Standard library');
            const dir=path.dirname(file);
            if (fs.existsSync(dir)) for (const item of fs.readdirSync(dir,{withFileTypes:true})) {
                if (!item.isFile() || !/^[a-zA-Z_]\w*\.kg$/.test(item.name)) continue;
                const other=path.join(dir,item.name), owner=item.name.slice(0,-3);
                if (other===file || moduleNames.has(owner) || (qualifier && owner!==qualifier)) continue;
                if (fs.statSync(other).size>1024*1024) continue;
                for (const d of declarations(read(other))) if (d.public && d.kind==='fn')
                    add(owner,owner,d.name,d.signature);
            }
            return [...items.values()];
        }
        if (!word) return null;
        const destination = await resolve(file,s,word);
        if (!destination) return null;
        const { file:target,index } = destination;
        const original = read(target);
        const origin = wordAt(original,index);
        if (method === 'definition') return {uri:uri(target),range:range(original,index,origin?.name.length||0)};
        if (method === 'hover') {
            const d = declarations(original).find(d => d.start===index);
            const label = d?.signature || original.split('\n')[position(original,index).line].trim();
            return {contents:{kind:'plaintext',value:label+(d?.docs?'\n\n'+d.docs:'')},range:range(s,word.start,word.name.length)};
        }
        if (origin?.name !== word.name || word.name === 'main' && method !== 'references') return null;
        if (method === 'prepareRename') return {range:range(s,word.start,word.name.length),placeholder:word.name};
        const rename = method==='rename';
        const next = params.newName;
        if (rename && (!/^[A-Za-z_]\w*$/.test(next)||words.includes(next))) throw new Error('Invalid Krygo identifier');
        const results = [], changes = {};
        const publicItem = declarations(original).find(d => d.start===index)?.public;
        for (const other of publicItem ? files(file) : [target]) {
            const src = read(other), tokens = occurrences(src), clean = tokens.code;
            for (const match of clean.matchAll(new RegExp('\\b'+word.name+'\\b','g'))) {
                const declaration = other===target && match.index===index;
                if (declaration && !rename && !params.context?.includeDeclaration) continue;
                if (!declaration) {
                    let found;
                    try { found=await resolve(other,src,wordAt(src,match.index,tokens)); }
                    catch (err) {
                        if (signal?.aborted || (rename && (other===target || other===file))) throw err;
                        continue;
                    }
                    if (found?.file!==target || found.index!==index) continue;
                }
                const span=range(src,match.index,word.name.length);
                results.push({uri:uri(other),range:span});
                if (rename) {
                    if (next!==word.name && new RegExp('\\b'+next+'\\b').test(clean)) throw new Error('Name already used in '+other);
                    (changes[uri(other)]??=[]).push({range:span,newText:next});
                }
            }
        }
        return rename ? {changes} : results;
    };
}
module.exports = { service, offset, range, position };
