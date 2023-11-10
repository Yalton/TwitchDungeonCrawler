import {useState} from 'react'
import useWebSocket from "react-use-websocket";
import {QueryClient, QueryClientProvider, useQuery} from "@tanstack/react-query";

import reactLogo from '/react.svg'
import viteLogo from '/vite.svg'
import './App.css'

import Bunnies from "./scenes/Bunny.tsx";

function App() {
    const WS_URL = 'http://127.0.0.1:3000/websocket';
    const [isSignedIn, setIsSignedIn] = useState(false); // State to track if user is signed in
    // const [count, setCount] = useState(0)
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
    
    // Example functions to handle user actions
    const handleSignUp = () => {
        // TODO!
        console.log('Sign Up');
    };

    const handleSignIn = () => {
        // TODO!
        setIsSignedIn(true);
        console.log('Sign In');
    };

    const handleSignOut = () => {
        // TODO!
        setIsSignedIn(false);
        console.log('Sign Out');
    };

    const handlePlay = () => {
        // TODO!
        console.log('Play');
    };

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
        {isSignedIn ? (
          <>
            <button onClick={handlePlay}>Play</button>
            <button onClick={handleSignOut}>Sign Out</button>
          </>
        ) : (
          <>
            <button onClick={handleSignUp}>Sign Up</button>
            <button onClick={handleSignIn}>Sign In</button>
          </>
        )}
      </div>
      <p>
        <Bunnies />
      </p>
    </>
  );
}

const AppWithProviders = () => {
    const client = new QueryClient()
    return (<QueryClientProvider client={client}>
        <App/>
    </QueryClientProvider>);
}

export default AppWithProviders
