package main

import (
	"log"

	dbxpluginsdk "github.com/t8y2/dbx/plugins/sdk/go/dbx-plugin-sdk"
)

func main() {
	metadata := dbxpluginsdk.Metadata{
		ID:           pluginID,
		Version:      pluginVersion,
		Capabilities: []string{"connections"},
	}
	server := dbxpluginsdk.NewServer(metadata, newLocalCSEPlugin())
	if err := server.Serve(); err != nil {
		log.Fatal(err)
	}
}
