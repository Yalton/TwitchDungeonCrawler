import { useState } from "react";
import reactLogo from "../assets/react.svg";
import viteLogo from "../assets/vite.svg";
import "./App.css";
import Bunnies from "./Bunny.tsx";

function App() {
  const [count, setCount] = useState(0);
import {useState} from 'react'
import useWebSocket from "react-use-websocket";
import {QueryClient, QueryClientProvider, useQuery} from "@tanstack/react-query";

import reactLogo from '/react.svg'
import viteLogo from '/vite.svg'
import './App.css'

import Bunnies from "./scenes/Bunny.tsx";

function App() {
    const WS_URL = 'http://127.0.0.1:3000/websocket';
    const [count, setCount] = useState(0)
    const {} = useQuery({
        queryKey: ['repoData'],
        queryFn: () =>
            fetch('http://127.0.0.1:3000/status').then(
                (res) => res.json(),
            ),
    })

    const {sendMessage} = useWebSocket(WS_URL, {
        onOpen: () => {
            console.log('WebSocket connection established.');
        },
        onError: () => {
            console.error('WebSocket error.');
        }
    });

    sendMessage("hey")

  return (
    <>
      <div>
        <a href="https://vitejs.dev" target="_blank">
          <img src={viteLogo} className="logo" alt="Vite logo" />
        </a>
        <a href="https://react.dev" target="_blank">
          <img src={reactLogo} className="logo react" alt="React logo" />
        </a>
      </div>
      <h1>Vite + React</h1>
      <div className="card">
        <button onClick={() => setCount((count) => count + 1)}>
          count is {count}
        </button>
        <p>
          Edit <code>component/App.tsx</code> and save to test HMR
        </p>
      </div>
      <p className="read-the-docs">
        Click on the Vite and React logos to learn more
      </p>
      <p>
        <Bunnies />
      </p>
    </>
  );
}

<<<<<<< HEAD
export default App;
=======
const AppWithProviders = () => {
    const client = new QueryClient()
    return (<QueryClientProvider client={client}>
        <App/>
    </QueryClientProvider>);
}

export default AppWithProviders
>>>>>>> 06c4f6408de3cb8f0f0dfbfc6e85223e3b9c5cfc
