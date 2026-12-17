import http from 'node:http'
import {readFileSync} from 'node:fs'
import {configuration,gateway} from './gate.mjs'
const read=n=>readFileSync('/run/secrets/'+n,'utf8').trim()
const config=configuration('production','view.kionov.com','kionov-cde-web-view',read('oidc'))
const server=http.createServer(gateway(config,read('gate'),''))
server.maxConnections=64
server.listen(8973,'127.0.0.1')
