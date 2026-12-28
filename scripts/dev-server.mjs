import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),"../web");
const types={".html":"text/html; charset=utf-8",".png":"image/png",".ico":"image/x-icon",".css":"text/css",".js":"text/javascript"};
http.createServer((req,res)=>{let p=decodeURIComponent((req.url||"/").split("?")[0]);if(p==="/")p="/index.html";const f=path.resolve(root,"."+p);if(!f.startsWith(root)){res.writeHead(403);return res.end("Forbidden")}fs.readFile(f,(err,data)=>{if(err){res.writeHead(404);return res.end("Not found")}res.writeHead(200,{"Content-Type":types[path.extname(f)]||"application/octet-stream"});res.end(data)})}).listen(1420,"127.0.0.1",()=>console.log("Roshan dev server on http://127.0.0.1:1420"));
