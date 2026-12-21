'use strict';
const v = require('vscode');
const { service } = require('./language');
const span = r => new v.Range(r.start.line,r.start.character,r.end.line,r.end.character);
function edits(changes) {
    const result = new v.WorkspaceEdit();
    for (const [uri, rows] of Object.entries(changes))
        for (const row of rows) result.replace(v.Uri.parse(uri),span(row.range),row.newText);
    return result;
}
function registerFeatures(context, language, binary, isKrygo) {
    async function call(method, doc, position, token, options={}) {
        if (!v.workspace.isTrusted) return null;
        const controller = new AbortController();
        const stop = token.onCancellationRequested(()=>controller.abort());
        try {
            const roots = (v.workspace.workspaceFolders || []).map(f=>f.uri.fsPath);
            const buffers = new Map(v.workspace.textDocuments.filter(isKrygo).map(d=>[d.fileName,d.getText()]));
            return await service({binary:binary(doc),roots,buffers,signal:controller.signal})(method,
                {textDocument:{uri:doc.uri.toString()},position,...options});
        } finally {stop.dispose();}
    }
    const l=v.languages;
    context.subscriptions.push(
        l.registerCompletionItemProvider(language,{
            async provideCompletionItems(d,p,t) {
                const items=await call('completion',d,p,t);
                return items?.map(x=>Object.assign(new v.CompletionItem(x.label,x.kind-1),
                    {detail:x.detail,documentation:x.documentation,additionalTextEdits:x.additionalTextEdits?.map(e=>v.TextEdit.replace(span(e.range),e.newText))}));
            }
        },':','.'),
        l.registerHoverProvider(language,{
            async provideHover(d,p,t) {
                const result=await call('hover',d,p,t);
                if (result) return new v.Hover(new v.MarkdownString().appendText(result.contents.value),span(result.range));
            }
        }),
        l.registerSignatureHelpProvider(language,{
            async provideSignatureHelp(d,p,t) {
                const result=await call('signatureHelp',d,p,t);
                if (!result) return;
                const out=new v.SignatureHelp();
                out.activeSignature=0;
                out.activeParameter=result.activeParameter;
                out.signatures=result.signatures.map(s=>{
                    const item=new v.SignatureInformation(s.label,s.documentation);
                    item.parameters=s.parameters.map(x=>new v.ParameterInformation(x.label));
                    return item;
                });
                return out;
            }
        },'(',','),
        l.registerReferenceProvider(language,{
            async provideReferences(d,p,context,t) {
                return (await call('references',d,p,t,{context}))?.map(x=>new v.Location(v.Uri.parse(x.uri),span(x.range)));
            }
        }),
        l.registerRenameProvider(language,{
            async prepareRename(d,p,t) {
                const r=await call('prepareRename',d,p,t);
                if (!r) throw new Error('Select a declared Krygo symbol');
                return {range:span(r.range),placeholder:r.placeholder};
            },
            async provideRenameEdits(d,p,newName,t) {
                const result=await call('rename',d,p,t,{newName});
                if (result) return edits(result.changes);
            }
        }),
        l.registerInlayHintsProvider(language,{
            async provideInlayHints(d,range,t) {
                const hints=await call('inlayHint',d,null,t,{range});
                return hints?.map(h=>Object.assign(new v.InlayHint(
                    new v.Position(h.position.line,h.position.character),h.label,h.kind),{paddingRight:h.paddingRight}));
            }
        }),
        l.registerCodeActionsProvider(language,{
            async provideCodeActions(d,r,context,t) {
                const actions=await call('codeAction',d,r.start,t,{context,range:r});
                return actions?.map(a=>{
                    const item=new v.CodeAction(a.title,a.kind==='quickfix'?v.CodeActionKind.QuickFix:v.CodeActionKind.RefactorRewrite);
                    item.edit=edits(a.edit.changes);
                    item.diagnostics=a.diagnostics;
                    return item;
                });
            }
        }, {providedCodeActionKinds:[v.CodeActionKind.QuickFix,v.CodeActionKind.RefactorRewrite]})
    );
}
module.exports={registerFeatures};
