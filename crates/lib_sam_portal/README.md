# lib_sam_portal

Main component responsible for interacting and abstracting the main SAM site

## Sub-components

The `portal` module is composed of the following sub-components:

- http
  - `SamOperations`: owns the configured HTTP client and performs raw
    communication with the website (endpoints, forms, cookies)
- pages
  - Pure decoding of the website's raw responses into data structures
- client
  - An abstraction client that encapsulates the websites capabilities,
    orchestrating operations and page decoding

```plantuml
@startuml
[http] <<internal>>
[pages] <<internal>>
[client] <<public>>

client --> http
client --> pages
@enduml
```
