package main

import (
    "fmt"
    "net"
    "net/http"
    "os"
)

func main() {
    l, err := net.Listen("tcp", "127.0.0.1:0")
    if err != nil { panic(err) }
    fmt.Fprintln(os.Stderr, l.Addr())
    http.HandleFunc("/health", func(w http.ResponseWriter, r *http.Request) {
        w.Header().Set("Content-Type", "application/json")
        fmt.Fprint(w, `{"service":"vertice","ok":true}`)
    })
    panic(http.Serve(l,nil))
}
