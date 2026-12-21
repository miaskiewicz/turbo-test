const testCase=globalThis.test||require('node:test');
const assert=require('node:assert/strict');
const util=require('node:util');
testCase('parseArgs reads string, boolean, short, multiple and default options',()=>{
 const options={
  file:{type:'string',short:'f'},
  verbose:{type:'boolean',short:'v'},
  tag:{type:'string',multiple:true},
  level:{type:'string',default:'info'},
 };
 const {values,positionals}=util.parseArgs({args:['-f','a.txt','-v','--tag=x','--tag','y'],options});
 assert.deepEqual({...values},{file:'a.txt',verbose:true,tag:['x','y'],level:'info'});
 assert.deepEqual(positionals,[]);
 assert.equal(util.parseArgs({args:['-ffile.txt'],options}).values.file,'file.txt');
 assert.equal(util.parseArgs({args:['-vf','b.txt'],options}).values.verbose,true);
 assert.equal(util.parseArgs({args:['-vf','b.txt'],options}).values.file,'b.txt');
 assert.equal(Object.getPrototypeOf(values),null);
});
testCase('parseArgs positionals, terminator, tokens and negation',()=>{
 const options={flag:{type:'boolean'},name:{type:'string'}};
 const result=util.parseArgs({args:['one','--flag','--','--name','two'],options,allowPositionals:true,tokens:true});
 assert.deepEqual(result.positionals,['one','--name','two']);
 assert.deepEqual(result.tokens.map((t)=>t.kind),['positional','option','option-terminator','positional','positional']);
 assert.deepEqual(result.tokens[1],{kind:'option',name:'flag',rawName:'--flag',index:1,value:undefined,inlineValue:undefined});
 assert.equal(util.parseArgs({args:['--no-flag'],options,allowNegative:true}).values.flag,false);
 assert.deepEqual({...util.parseArgs({args:['--x','--y=1','p'],strict:false}).values},{x:true,y:'1'});
 assert.deepEqual(util.parseArgs({args:['--x','p'],strict:false}).positionals,['p']);
});
testCase('parseArgs throws Node errors for bad usage and bad config',()=>{
 const options={name:{type:'string'},flag:{type:'boolean'}};
 assert.throws(()=>util.parseArgs({args:['--nope'],options}),{code:'ERR_PARSE_ARGS_UNKNOWN_OPTION'});
 assert.throws(()=>util.parseArgs({args:['--name'],options}),{code:'ERR_PARSE_ARGS_INVALID_OPTION_VALUE',message:"Option '--name <value>' argument missing"});
 assert.throws(()=>util.parseArgs({args:['--flag=1'],options}),{code:'ERR_PARSE_ARGS_INVALID_OPTION_VALUE'});
 assert.throws(()=>util.parseArgs({args:['x'],options}),{code:'ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL'});
 assert.throws(()=>util.parseArgs({args:['--no-name'],options,allowNegative:true}),{code:'ERR_PARSE_ARGS_UNKNOWN_OPTION'});
 assert.throws(()=>util.parseArgs({args:['--name','--flag'],options}),{code:'ERR_PARSE_ARGS_INVALID_OPTION_VALUE'});
 assert.throws(()=>util.parseArgs({args:'x'}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.parseArgs({args:[],options:{a:{type:'number'}}}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.parseArgs({args:[],options:{a:{type:'string',short:'ab'}}}),{code:'ERR_INVALID_ARG_VALUE'});
 assert.throws(()=>util.parseArgs({args:[],options:{a:{type:'string',default:1}}}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.parseArgs({args:[],options:{a:{type:'boolean',multiple:1}}}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.deepEqual({...util.parseArgs({args:[],options:{a:{type:'boolean',multiple:true,default:[true]}}}).values},{a:[true]});
 assert.deepEqual({...util.parseArgs({args:[],options:{}}).values},{});
});
