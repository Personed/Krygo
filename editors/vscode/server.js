'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { fileURLToPath,pathToFileURL } = require('node:url');
const { service,offset } = require('./language');
const { snapshot,utf16 } = require('./core');

const binary = process.env.KRYGO_BIN || 'krygo';
const cache = fs.mkdtempSync(path.join(os.tmpdir(),'krygo-lsp-'));
const versions = new Map();
const buffers = new Map(), pending = new Map(), checking = new Map(), reports = new Map();
const methods = new Set(['completion','signatureHelp','hover','definition','documentSymbol','formatting',
    'prepareRename','rename','references','codeAction','inlayHint']);
let roots=[], stopped=false, initialized=false;
const capabilities = {
    positionEncoding:'utf-16',textDocumentSync:{openClose:true,change:2,save:true},
    completionProvider:{triggerCharacters:[':', '.']},signatureHelpProvider:{triggerCharacters:['(',',']},
    hoverProvider:true,definitionProvider:true,documentSymbolProvider:true,documentFormattingProvider:true,
    renameProvider:{prepareProvider:true},referencesProvider:true,inlayHintProvider:true,codeActionProvider:{codeActionKinds:['quickfix','refactor.rewrite']}
};
function cancel(file) {
    const current=checking.get(file);
    if (current) { clearTimeout(current.timer); current.controller.abort(); checking.delete(file); }
}
process.on('exit',()=>{
    for (const file of checking.keys()) cancel(file);
    fs.rmSync(cache,{recursive:true,force:true});
});
function send(message) {
    const data=Buffer.from(JSON.stringify({jsonrpc:'2.0',...message}));
    process.stdout.write('Content-Length: '+data.length+'\r\n\r\n');
    process.stdout.write(data);
}
function publish(file,report) {
    const affected=new Set([file,reports.get(file)?.file,report?.file]);
    if (report) reports.set(file,report);
    else reports.delete(file);
    for (const dest of affected) if (dest) {
        const diagnostics=[...reports.values()].filter(r=>r.file===dest).map(r=>r.diagnostic);
        send({method:'textDocument/publishDiagnostics',params:{uri:pathToFileURL(dest).href,
            version:versions.get(dest),diagnostics}});
    }
}
function schedule(file) {
    cancel(file);
    const controller=new AbortController();
    const {signal}=controller;
    const timer=setTimeout(async()=>{
        try {
            const report=await snapshot(binary,['check',file,'--json','--stdin','--incremental',cache],
                file,buffers.get(file),buffers,signal);
            if (signal.aborted) return;
            if (report.ok) return publish(file);
            const target=path.resolve(path.dirname(file),report.file);
            const text=buffers.get(target)??fs.readFileSync(target,'utf8');
            const line=report.line-1, row=text.split('\n')[line]||'';
            const start={line,character:utf16(row,report.column)};
            const end={line,character:utf16(row,report.column+1)};
            publish(file,{file:target,diagnostic:{range:{start,end},severity:1,code:report.code,
                source:'Krygo',message:report.message}});
        } catch (e) {
            if (!signal.aborted) send({method:'window/logMessage',params:{type:1,message:e.message}});
        } finally { if (!signal.aborted) checking.delete(file); }
    },125);
    checking.set(file,{controller,timer});
}
async function handle(message) {
    if (!message || message.jsonrpc!=='2.0' || typeof message.method!=='string')
        return send({id:null,error:{code:-32600,message:'Invalid request'}});
    const {id,method,params={}}=message;
    const respond=result=>send({id,result});
    const fail=(code,message)=>{if(id!==undefined) send({id,error:{code,message}});};
    try {
        if (method==='exit') process.exit(stopped?0:1);
        if (stopped) return fail(-32600,'Server shut down');
        if (method==='initialize') {
            if (initialized) return fail(-32600,'Already initialized');
            roots=(params.workspaceFolders?.map(f=>f.uri) || (params.rootUri?[params.rootUri]:[]))
                .filter(u=>u.startsWith('file:')).map(u=>fileURLToPath(u));
            initialized=true;
            return respond({capabilities,serverInfo:{name:'Krygo'}});
        }
        if (!initialized) return fail(-32002,'Server not initialized');
        if (method==='shutdown') {
            stopped=true;
            for (const file of checking.keys()) cancel(file);
            for (const controller of pending.values()) controller.abort();
            return respond(null);
        }
        if (method==='$/cancelRequest') return pending.get(params.id)?.abort();
        if (!method?.startsWith('textDocument/')) return fail(-32601,'Unknown method');
        const action=method.slice('textDocument/'.length);
        const doc=params.textDocument, file=fileURLToPath(doc.uri);
        if (action==='didClose') {cancel(file);versions.delete(file);buffers.delete(file);for(const f of buffers.keys()) schedule(f);return publish(file);}
        if (action==='didOpen') {
            if (typeof doc.text!=='string' || !Number.isInteger(doc.version)) return;
            versions.set(file,doc.version);
            buffers.set(file,doc.text);
            for(const f of buffers.keys()) schedule(f);return;
        }
        if (action==='didSave') {for (const f of buffers.keys()) schedule(f);return;}
        if (action==='didChange') {
            if (!buffers.has(file) || !Number.isInteger(doc.version) || doc.version<=versions.get(file)) return;
            // Apply the entire change set before committing its new version.
            let text=buffers.get(file);
            for (const {text:insert,range:r} of params.contentChanges) {
                if (typeof insert!=='string') return;
                if (!r) { text=insert; continue; }
                const start=offset(text,r.start), end=offset(text,r.end);
                if (end<start) return;
                text=text.slice(0,start)+insert+text.slice(end);
            }
            versions.set(file,doc.version);
            buffers.set(file,text);
            for(const f of buffers.keys()) schedule(f);return;
        }
        if (id===undefined) return;
        if (!methods.has(action)) return fail(-32601,'Unknown method');
        const controller=new AbortController();
        pending.set(id,controller);
        const result=await service({binary,roots,buffers:new Map(buffers),signal:controller.signal})(action,params);
        if (controller.signal.aborted) return fail(-32800,'Cancelled');
        respond(result);
    } catch (err) { fail(err.name==='AbortError'?-32800:-32602,err.message); }
    finally {pending.delete(id);}
}
let buffer=Buffer.alloc(0);
process.stdin.on('data',chunk=>{
    buffer=Buffer.concat([buffer,chunk]);
    while (buffer.length) {
        const end=buffer.indexOf('\r\n\r\n');
        if (end<0) {if (buffer.length>8192) process.exit(1);return;}
        const header=buffer.subarray(0,end).toString('ascii');
        const length=Number(/^Content-Length: *(\d+)\s*$/im.exec(header)?.[1]);
        if (!Number.isSafeInteger(length)||length>16*1024*1024) process.exit(1);
        if (buffer.length<end+4+length) return;
        const body=buffer.subarray(end+4,end+4+length);
        buffer=buffer.subarray(end+4+length);
        try {void handle(JSON.parse(body.toString('utf8')));}
        catch {send({id:null,error:{code:-32700,message:'Invalid JSON'}});}
    }
});
