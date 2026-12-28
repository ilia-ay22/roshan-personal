import fs from "node:fs";
import path from "node:path";
const src=path.resolve("web"),dst=path.resolve("dist");
fs.rmSync(dst,{recursive:true,force:true});fs.cpSync(src,dst,{recursive:true});
console.log("Copied Roshan frontend to dist/");
