function named(name){return Object.defineProperty(function(){},'name',{value:name,configurable:true})}
module.exports={ordinary:function actualName(){},underscore:function with_under_score(){},numeric:named('1name'),keyword:named('default'),punctuation:named('a.b-name'),bound:named('bound bound simple_name'),special:named('bound mockConstructor'),empty:named('')};
