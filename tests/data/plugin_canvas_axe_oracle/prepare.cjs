const fs=require('node:fs');
const path=require('node:path');
const root=path.resolve(__dirname,'../../..');
const engine=JSON.stringify(require.resolve('axe-core'));
const source=fs.readFileSync(path.join(root,'src/plugin_axe_adapter.js'),'utf8')
  .replace('__TT_AXE_CORE__',engine).replace('__TT_AXE_JEST__','true');
fs.writeFileSync(path.join(__dirname,'.generated-axe-adapter.cjs'),source);
