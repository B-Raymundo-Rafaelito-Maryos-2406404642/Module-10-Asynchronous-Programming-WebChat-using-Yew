# Tutorial 3: WebChat Using Yew

## Experiment 3.1: Original Code

This codebase features the initial YewChat web frontend alongside the JavaScript-based websocket server, both from https://blog.devgenius.io/lets-build-a-websockets-project-with-rust-and-yew-0-19-60720367399f. Built using Rust, Yew, WebAssembly, and webpack, the client interacts with a backend server monitoring port `8080`, while the frontend itself operates on port `8000` via the browser. For proper functionality, both applications need to execute simultaneously since the frontend links directly to `ws://127.0.0.1:8080`. Big thanks to Ega Sudjali for updating the local development configurations to ensure the legacy code builds successfully on modern Rust, Node, and Windows environments without altering the core application features. Once both processes are active, individuals can access the website, set a nickname, enter the chat room, and transmit messages across the websocket architecture.

## How to Run

Launch the websocket backend application:
```bash
cd SimpleWebsocketServer
npm install
npm start
```

Launch the Yew frontend application in a separate command line window:
```bash
cd YewChat
npm install
npm start
```

Access the web interface by navigating to:
```text
http://localhost:8000
```

## Screenshots

### Websocket Server and Yew Client

The backend websocket component operates via port `8080` to accept incoming browser sessions. While the Yew client frontend application is hosted using webpack dev server on port `8000`.

![Yew client terminal running webpack dev server and Websocket server running on port 8080](assets/3.1_start_client_and_server.png)

### Login Page

![YewChat login page](assets/3.1_login_page.png)

### Chat Page: Send a Message

When in the chat page, user can input text and dispatch it via the active websocket link. Then, the user interface renders the delivered text on screen following a successful websocket transmission.

![Chat page: Send a message from the YewChat Client to the Websocket server](assets/3.1_chat_page.png)

### Server After Message

The backend logs network events and maintains the communication flow alive as data is transmitted.

![Websocket server after a message from chat page is delivered](assets/3.1_server_after_send_message.png)
