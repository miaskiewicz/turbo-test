// Box rendering for stream-backed console.table output.
const __consoleCell = value => __util.inspect(value, {depth:value !== null && typeof value === 'object' && !Array.isArray(value) && Object.keys(value).length > 2 ? -1 : 0,maxArrayLength:3,breakLength:Infinity});
function __consoleTableRows(data, properties) {
  if (data instanceof Map) return {head:['(iteration index)','Key','Values'], rows:[...data].map(([key,value],i)=>[String(i),__consoleCell(key),__consoleCell(value)])};
  if (data instanceof Set) return {head:['(iteration index)','Values'], rows:[...data].map((value,i)=>[String(i),__consoleCell(value)])};
  const entries = Object.entries(data);
  const columns = properties || [...new Set(entries.flatMap(([,value])=>value !== null && typeof value === 'object' ? Object.keys(value) : []))];
  const values = entries.some(([,value])=>value === null || typeof value !== 'object');
  const head = ['(index)', ...columns]; if (values) head.push('Values');
  return {head, rows:entries.map(([key,value])=>__consoleTableRow(key,value,columns,values))};
}
function __consoleTableRow(key, value, columns, values) {
  const object = value !== null && typeof value === 'object';
  const cells = [key, ...columns.map(column=>object && Object.hasOwn(value,column) ? __consoleCell(value[column]) : '')];
  if (values) cells.push(object ? '' : __consoleCell(value));
  return cells;
}
function __consoleTable(data, properties) {
  if (properties !== undefined && !Array.isArray(properties)) throw Object.assign(new TypeError('properties must be an array'),{code:'ERR_INVALID_ARG_TYPE'});
  if (data === null || typeof data !== 'object') return __util.format(data);
  const {head, rows} = __consoleTableRows(data, properties);
  const width = head.map((name,i)=>rows.reduce((maximum,row)=>Math.max(maximum,String(row[i]).length),name.length));
  const line = (left,middle,right)=>left + width.map(size=>'─'.repeat(size+2)).join(middle) + right;
  const row = cells=>'│ ' + cells.map((cell,i)=>{const extra=width[i]-String(cell).length;return cell+' '.repeat(extra);}).join(' │ ')+' │';
  return [line('┌','┬','┐'),row(head),line('├','┼','┤'),...rows.map(row),line('└','┴','┘')].join('\n');
}
