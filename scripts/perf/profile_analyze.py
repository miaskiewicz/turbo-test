#!/usr/bin/env python3
"""Summarize native samples and diagnostic V8 CPU profiles without treating them as timings."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re

BUCKETS=[
 ('wait',r'psynch_cvwait|ulock_wait|kevent|__wait4|mach_msg|__workq|semaphore_wait'),
 ('v8_parse_compile',r'Scanner|Parser|AstValue|AstRawString|BytecodeGenerator|BytecodeArray|CompileLazy|Compile|Deserialize|CodeSerializer'),
 ('gc',r'Scaveng|Marking|Sweeper|RecordWrite|FreeList|Evacuat|IteratePointers|Heap::|ConcurrentMarking'),
 ('native_dom',r'turbo_dom|browser_env|taffy|tiny_skia|html5ever|selectors::|cssparser'),
 ('properties_ic',r'LoadIC|StoreIC|KeyedLoad|KeyedStore|Megamorphic|MigrateToMap|LookupIterator|CreateDataProperty'),
 ('memory',r'malloc|free|memmove|memset|memcpy|xzm|nanov2|alloc::'),
 ('filesystem',r'pread|read\$|read_nocancel|write\$|open\$|fstat|stat64|std::fs|std::sys::fs'),
 ('js_execution',r'Builtins_|Interpreter|JSEntry|CallApi|Execute|JSFunction'),
]


def native(path):
    paths=sorted(path.glob('native-sample-*.txt')) if path.is_dir() else [path]
    symbols=Counter();invalid=[]
    for source in paths:
        text=source.read_text();marker='Sort by top of stack'
        if marker not in text:
            invalid.append(str(source));continue
        section=text.split(marker,1)[1].split('Binary Images',1)[0]
        for line in section.splitlines():
            match=re.match(r'^\s*(.+?)\s+(\d+)\s*$',line)
            if match:symbols[match[1]]+=int(match[2])
    totals=Counter()
    for name,count in symbols.items():
        bucket=next((key for key,pattern in BUCKETS if re.search(pattern,name,re.I)),'unclassified')
        totals[bucket]+=count
    return {'valid':bool(symbols),'chunks':len(paths),'invalid_chunks':invalid,'collapsed_samples':sum(symbols.values()),'exclusive_buckets':dict(totals),
            'top_symbols':symbols.most_common(60),'limits':'All-thread native sampling; attach misses some startup. Unclassified JIT symbols remain explicit.'}


def javascript(directory):
    direct=Counter();inclusive=Counter();files=[];negative=0
    for path in sorted(directory.glob('*.json')):
        raw=json.loads(path.read_text());response=raw['response']
        if 'error' in response:raise ValueError(f'Inspector failed: {path}: {response}')
        profile=response['result']['profile'];nodes={row['id']:row for row in profile['nodes']};parent={child:row['id'] for row in profile['nodes'] for child in row.get('children',[])}
        samples=profile.get('samples',[]);deltas=profile.get('timeDeltas',[])
        if len(samples)!=len(deltas):raise ValueError(f'Sample/delta length mismatch: {path}')
        def key(identifier):
            frame=nodes[identifier]['callFrame'];return (frame.get('url',''),frame.get('functionName',''),frame.get('lineNumber',-1))
        for identifier,weight in zip(samples,deltas):
            if weight<0:negative+=1
            direct[key(identifier)]+=weight
            seen=set();current=identifier
            while current in nodes:
                if current in seen:raise ValueError(f'Profile cycle: {path}')
                seen.add(current);inclusive[key(current)]+=weight
                current=parent.get(current)
        files.append({'entry':raw['entry'],'sample_count':len(samples),'sampled_microseconds':sum(deltas)})
    def rows(values):return [{'url':key[0],'function':key[1],'line_zero_based':key[2],'sampled_microseconds':value} for key,value in values.most_common(70)]
    return {'files':files,'profile_count':len(files),'sample_count':sum(row['sample_count'] for row in files),'negative_deltas':negative,
            'self':rows(direct),'inclusive':rows(inclusive),'limits':'Diagnostic Inspector sampling build. Sampled time is not measured native CPU or an uninstrumented performance result.'}


def resource_samples(path):
    rows=[json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    peaks=Counter()
    for row in rows:
        for process in row['processes']:
            name=process['name'];peaks[name]=max(peaks[name],process['rss_kib'])
    return {'valid':bool(rows),'sample_count':len(rows),'peak_sum_rss_kib':max((row['sum_rss_kib'] for row in rows),default=0),
            'peak_individual_rss_kib_by_name':dict(peaks),'limits':'Summed RSS double-counts shared pages; ps CPU percentages are lifetime averages, not interval CPU measurements.'}


def compact_capture(directory):
    report=json.loads((directory/'hotspots.json').read_text())
    value={'metadata':report['metadata'],'correctness':{'warmup_counts':report['warmup']['results']['counts'],'capture_counts':report['capture']['results']['counts'],'passed':report['capture']['passed']},
           'observed_profile_metrics':report['capture']['metrics'],'native':report['native'],'resources':report['resources']}
    if 'javascript' in report:
        data=report['javascript'];value['javascript']={key:item for key,item in data.items() if key!='files'}
        value['javascript']['largest_sampled_files']=sorted(data['files'],key=lambda row:row['sampled_microseconds'],reverse=True)[:20]
    value['raw_capture_directory']=str(directory)
    value['limits']='Diagnostic capture only; never use these observed times to accept a performance change. Use uninstrumented matched A/B runs.'
    return value


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--capture',type=Path);parser.add_argument('--native',type=Path);parser.add_argument('--javascript',type=Path);parser.add_argument('--resources',type=Path);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    out=compact_capture(args.capture) if args.capture else {}
    if args.native:out['native']=native(args.native)
    if args.javascript:out['javascript']=javascript(args.javascript)
    if args.resources:out['resources']=resource_samples(args.resources)
    args.output.parent.mkdir(parents=True,exist_ok=True);args.output.write_text(json.dumps(out,indent=2)+'\n')
    print(args.output)


if __name__=='__main__':main()
