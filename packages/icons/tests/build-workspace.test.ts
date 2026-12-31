import { describe, expect, test } from "bun:test";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { activateVerifiedDist, requireIgnoredDist, verifyWorkspaceManifest, readWorkspaceManifest } from "../scripts/build-workspace.ts";

const temp = () => mkdtempSync(join(realpathSync(tmpdir()), "solace-icon009-workspace-test-"));
const text = (p: string) => readFileSync(p, "utf8");
const raw = (x: unknown) => JSON.stringify(x, null, 2) + "\n";
const external = {
  name: "solace-icons", version: "0.0.0", private: true, type: "module",
  exports: { "./undo": {types:"./dist/glyphs/undo/default.d.ts",import:"./dist/glyphs/undo/default.js",default:"./dist/glyphs/undo/default.js"} },
  files: ["dist/glyphs/undo/default.d.ts", "dist/glyphs/undo/default.js"],
};
const scripts = {check:"bun check --no-script -p tsconfig.json",build:"bun scripts/build-workspace.ts",test:"bun run check && bun test --check tests/*.test.ts"};
const populate = (dir: string) => { mkdirSync(join(dir,"glyphs","undo"), {recursive:true}); writeFileSync(join(dir,"glyphs/undo/default.js"),"actual glyph\n"); writeFileSync(join(dir,"glyphs/undo/default.d.ts"),"actual type\n"); };
const git = (root: string, ...args: string[]) => { const r = Bun.spawnSync(["git", "-C", root, ...args], {stdout:"pipe",stderr:"pipe"}); if (r.exitCode !== 0) throw new Error("fixture-git"); };

describe("scope-bound workspace dist activation", () => {
  test("source manifest must be exact generated projection plus fixed scripts", () => {
    expect(() => verifyWorkspaceManifest(raw({...external,scripts}), raw(external))).not.toThrow();
    for (const wrong of [
      {...external, scripts, exports:{...external.exports, ".": external.exports["./undo"]}},
      {...external, scripts, exports:{"./*": external.exports["./undo"]}},
      {...external, scripts, dependencies:{bad:"1"}},
      {...external, scripts, files:[external.files[0]]},
      {...external, scripts:{...scripts, prepack:"unknown"}},
    ]) expect(() => verifyWorkspaceManifest(raw(wrong), raw(external))).toThrow("workspace-manifest-drift");
  });
  test("source manifest is a bounded regular unlinked owned file", () => {
    const p=temp();
    try {
      const owner=join(p,"owner"), file=join(owner,"package.json"); mkdirSync(owner); writeFileSync(file,raw({...external,scripts}));
      expect(readWorkspaceManifest(owner).toString("utf8")).toBe(raw({...external,scripts}));
      rmSync(file); writeFileSync(join(p,"other.json"),"unrelated fixture\n"); symlinkSync(join(p,"other.json"),file);
      expect(() => readWorkspaceManifest(owner)).toThrow("workspace-source-manifest-refused");
      expect(text(join(p,"other.json"))).toBe("unrelated fixture\n"); rmSync(file);
      writeFileSync(file,Buffer.alloc(1_048_577)); expect(() => readWorkspaceManifest(owner)).toThrow("workspace-source-manifest-refused");
    } finally {rmSync(p,{recursive:true,force:true});}
  });
  test("fresh complete move and exact existing no-op", () => {
    const p=temp();
    try {
      const generated=join(p,"generated"), repeated=join(p,"repeated"), target=join(p,"dist"); populate(generated); populate(repeated);
      expect(activateVerifiedDist(generated,target)).toBe("activated");
      expect(() => lstatSync(generated)).toThrow();
      const before=lstatSync(target).ino;
      expect(activateVerifiedDist(repeated,target)).toBe("unchanged");
      expect(lstatSync(target).ino).toBe(before); expect(text(join(target,"glyphs/undo/default.js"))).toBe("actual glyph\n");
      expect(text(join(repeated,"glyphs/undo/default.d.ts"))).toBe("actual type\n");
    } finally {rmSync(p,{recursive:true,force:true});}
  });
  test("changed, extra, empty-directory, missing, linked member or dangling root refuse without replacement", () => {
    const p=temp();
    try {
      const generated=join(p,"generated"); populate(generated);
      for(const kind of ["changed","extra","empty","missing","link","dangling-root"]){
        const target=join(p,kind); if(kind==="dangling-root") symlinkSync(join(p,"absent"),target,"dir"); else populate(target);
        if(kind==="changed") writeFileSync(join(target,"glyphs/undo/default.js"),"different\n");
        if(kind==="extra") writeFileSync(join(target,"extra"),"preserve\n");
        if(kind==="empty") mkdirSync(join(target,"empty"));
        if(kind==="missing") rmSync(join(target,"glyphs/undo/default.js"));
        if(kind==="link") symlinkSync(join(generated,"glyphs/undo/default.js"),join(target,"unknown"));
        const before=lstatSync(target).ino;
        expect(() => activateVerifiedDist(generated,target)).toThrow(); expect(lstatSync(target).ino).toBe(before);
        expect(text(join(generated,"glyphs/undo/default.js"))).toBe("actual glyph\n");
        if(kind==="changed") expect(text(join(target,"glyphs/undo/default.js"))).toBe("different\n");
        if(kind==="extra") expect(text(join(target,"extra"))).toBe("preserve\n");
        if(kind==="empty") expect(readdirSync(join(target,"empty"))).toEqual([]);
        if(kind==="missing") expect(() => lstatSync(join(target,"glyphs/undo/default.js"))).toThrow();
        if(kind==="link") expect(lstatSync(join(target,"unknown")).isSymbolicLink()).toBe(true);
        if(kind==="dangling-root") expect(lstatSync(target).isSymbolicLink()).toBe(true);
      }
    } finally {rmSync(p,{recursive:true,force:true});}
  });
  test("actual Git must ignore dist and have no tracked nested path", () => {
    const p=temp();
    try{
      git(p,"init","--quiet");
      expect(() => requireIgnoredDist(p)).toThrow("dist-not-ignored");
      writeFileSync(join(p,".gitignore"),"dist/\n"); expect(() => requireIgnoredDist(p)).not.toThrow();
      populate(join(p,"dist")); git(p,"add","--force","dist/glyphs/undo/default.js");
      expect(() => requireIgnoredDist(p)).toThrow("dist-tracked"); expect(text(join(p,"dist/glyphs/undo/default.js"))).toBe("actual glyph\n");
    } finally {rmSync(p,{recursive:true,force:true});}
  });
});
