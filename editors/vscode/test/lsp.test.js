'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { spawn } = require('node:child_process');
const { pathToFileURL } = require('node:url');
const { service, position,offset } = require('../language');
const binary = process.env.KRYGO_BIN || path.resolve(__dirname,
    '../../../target/debug/krygo'+(process.platform==='win32'?'.exe':''));

test('resolve imports and rename across buffers without changing comments or unrelated locals',async t=>{
    const dir=fs.mkdtempSync(path.join(os.tmpdir(),'krygo service '));
    t.after(()=>fs.rmSync(dir,{recursive:true,force:true}));
    const file=path.join(dir,'main.kg'), lib=path.join(dir,'rules.kg');
    const code='import rules as r\nfn main() uses Console { print("score 🚀") print(r::score(2, 3)) } // score\n';
    const module='/// Add race points\npub fn score(a: Int, b: Int) -> Int { return a + b }\nfn private() {}\n';
    const buffers=new Map([[file,code],[lib,module]]);
    for (const [name,text] of buffers) fs.writeFileSync(name,text);
    fs.writeFileSync(path.join(dir,'other.kg'),'fn score() {} fn example() { score() }');
    const request=service({binary,roots:[dir],buffers});
    const at=(method,match,extra={})=>request(method,{textDocument:{uri:pathToFileURL(file).href},
        position:position(code,code.indexOf(match)), ...extra});
    const items=await at('completion','score(2');
    assert.deepEqual(items.map(x=>x.label),['score']);
    assert.match((await at('hover','score(2')).contents.value,/Add race points/);
    const sig=await at('signatureHelp','3)');
    assert.equal(sig.activeParameter,1);
    assert.equal(sig.signatures[0].parameters[1].label,'b: Int');
    const refs=await at('references','score(2',{context:{includeDeclaration:false}});
    assert.equal(refs.length,1);
    assert.equal(offset(code,refs[0].range.start),code.indexOf('score(2'));
    const {changes}=await at('rename','score(2',{newName:'points'});
    assert.equal(Object.keys(changes).length,2);
    assert.equal(changes[pathToFileURL(file).href].length,1);
    await assert.rejects(at('rename','score(2',{newName:'fn'}),/Invalid/);
    const local='fn a(x: Int)->Int uses Console { print("🚀 {x} {{x}}") return x } fn b(x: Int)->Int{return x}';
    buffers.set(file,local);
    const result=await request('rename',{textDocument:{uri:pathToFileURL(file).href},
        position:position(local,local.indexOf('x:')),newName:'race'});
    const edits=result.changes[pathToFileURL(file).href];
    assert.deepEqual(edits.map(e=>offset(local,e.range.start)),[local.indexOf('x:'),local.indexOf('{x}')+1,local.indexOf('x }')]);
});

test('stdio server accepts fragmented frames, incremental UTF-16 edits and effect fixes',{timeout:15000},async t=>{
    const root=fs.mkdtempSync(path.join(os.tmpdir(),'krygo lsp '));
    const child=spawn(binary,['lsp'],{cwd:root,stdio:['pipe','pipe','inherit']});
    t.after(()=>{child.kill();fs.rmSync(root,{recursive:true,force:true});});
    const queue=[],waiting=[];
    const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise(resolve=>waiting.push(resolve));
    let buffer=Buffer.alloc(0);
    child.stdout.on('data',part=>{
        buffer=Buffer.concat([buffer,part]);
        while(buffer.length){
            const end=buffer.indexOf('\r\n\r\n');
            if(end<0)return;
            const n=Number(buffer.subarray(0,end).toString().split(':')[1]);
            if(buffer.length<end+4+n)return;
            const msg=JSON.parse(buffer.subarray(end+4,end+4+n).toString());
            buffer=buffer.subarray(end+4+n);
            if(waiting.length) waiting.shift()(msg);
            else queue.push(msg);
        }
    });
    function send(method,params,id){
        const data=JSON.stringify({jsonrpc:'2.0',id,method,params});
        child.stdin.write('Content-Length: ');
        child.stdin.write(Buffer.byteLength(data)+'\r\n\r\n'+data);
    }
    send('shutdown',null,0);
    assert.equal((await next()).error.code,-32002);
    send('initialize',{rootUri:pathToFileURL(root).href},1);
    assert.equal((await next()).result.capabilities.textDocumentSync.change,2);
    const uri=pathToFileURL(path.join(root,'main.kg')).href;
    const text='fn main() { print("Vitória 🚀") }';
    send('textDocument/didOpen',{textDocument:{uri,version:1,text}});
    const {diagnostics}= (await next()).params;
    assert.equal(diagnostics[0].code,'E040');
    send('textDocument/codeAction',{textDocument:{uri},context:{diagnostics}},2);
    const edit=(await next()).result[0].edit.changes[uri][0];
    assert.equal(edit.newText,' uses Console ');
    send('textDocument/didChange',{textDocument:{uri,version:2},contentChanges:[{range:edit.range,text:edit.newText}]});
    // A stale change, then an invalid second edit, must not replace the fixed buffer.
    send('textDocument/didChange',{textDocument:{uri,version:1},contentChanges:[{text}]});
    send('textDocument/didChange',{textDocument:{uri,version:3},contentChanges:[
        {text},{range:{start:{line:0,character:2},end:{line:0,character:1}},text:'x'}
    ]});
    const fixed=(await next()).params;
    assert.equal(fixed.version,2);
    assert.deepEqual(fixed.diagnostics,[]);
    send('textDocument/didChange',{textDocument:{uri,version:3},contentChanges:[{text}]});
    const changed=(await next()).params;
    assert.equal(changed.version,3);
    assert.equal(changed.diagnostics[0].code,'E040');
    send('shutdown',null,3);
    assert.equal((await next()).result,null);
    send('exit');
    assert.equal(await new Promise(resolve=>child.once('exit',resolve)),0);
});

test('unsaved dependency graph, imports, parameter hints and checked refactors',async t=>{
    const {snapshot}=require('../core');
    const root=fs.mkdtempSync(path.join(os.tmpdir(),'krygo overlays '));
    t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
    const file=path.join(root,'main.kg'), lib=path.join(root,'scores.kg');
    const code='import scores\nfn main() uses Console {\n    var laps = 17\n    print(scores::total(laps, 2))\n}\n';
    const dep='// 🚀\npub fn total(rounds: Int, scale: Int) -> Int { return rounds * scale }';
    fs.writeFileSync(file,'fn main() {}');
    fs.writeFileSync(lib,'pub fn old() {}');
    const buffers=new Map([[file,code],[lib,dep]]);
    const check=()=>snapshot(binary,['check',file,'--json','--stdin','--incremental',path.join(root,'cache')],file,code,buffers);
    assert.equal((await check()).ok,true);
    buffers.set(lib,dep.replace('rounds * scale','unknown'));
    assert.equal(path.resolve(root,(await check()).file),lib);
    buffers.set(lib,dep);
    assert.equal((await check()).ok,true);
    assert.equal(fs.readFileSync(lib,'utf8'),'pub fn old() {}');
    const request=service({binary,roots:[root],buffers});
    const ask=(method,extra={})=>request(method,{textDocument:{uri:pathToFileURL(file).href},...extra});
    const hints=await ask('inlayHint');
    assert.deepEqual(hints.map(h=>h.label),[': Int','rounds:','scale:']);
    const actions=await ask('codeAction',{position:{line:2,character:5},context:{diagnostics:[]}});
    assert.equal(actions.filter(x=>x.kind==='refactor.rewrite').length,2);
    buffers.set(file,'fn main() { scores::to }');
    const items=await ask('completion',{position:{line:0,character:22}});
    assert.equal(items.find(x=>x.label==='total').additionalTextEdits[0].newText,'import scores\n');
    buffers.set(file,'fn main() {\n var i = 1\n i = 2\n}');
    const edits=await ask('codeAction',{position:{line:1,character:3},context:{diagnostics:[]}});
    assert.ok(!edits.some(x=>x.title.includes('immutable')));
});
