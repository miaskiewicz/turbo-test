import {identity} from './cycle-a.mjs'; import {platform} from 'node:os'; export function get(){return identity()+':'+platform()}
