'use strict';
const server = require('node:http').createServer((req, res) => {
    res.writeHead(req.method === 'GET' && req.url === '/health' ? 200 : 404,
        {'Content-Type': 'application/json'});
    res.end('{"service":"vertice","ok":true}');
});
server.listen(0, '127.0.0.1', () => console.error('127.0.0.1:' + server.address().port));
