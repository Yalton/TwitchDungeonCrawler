<<<<<<< HEAD
// import { useState } from "react";
=======
import { useState, useEffect } from "react";
>>>>>>> 04aa3d39c42ce46e81faf12924969aa755dcb562
import useWebSocket from "react-use-websocket";
import {
  QueryClient,
  QueryClientProvider,
  // useQuery,
} from "@tanstack/react-query";
<<<<<<< HEAD
import { Stage, Container, Sprite } from "@pixi/react";

// import reactLogo from "/react.svg";
// import viteLogo from "/vite.svg";
=======
import { Stage } from "@pixi/react";
import Room  from "./Room"
import {TileData} from "./Tile";

// Main Game component
const Game = () => {
  const WS_URL = "ws://127.0.0.1:3000/websocket"; // Replace with your WebSocket URL
  const [spritesData, setSpritesData] = useState<TileData[]>([]);
>>>>>>> 04aa3d39c42ce46e81faf12924969aa755dcb562

  // WebSocket hook
  const { } = useWebSocket(WS_URL, {
    onOpen: () => console.log("Connected to WebSocket"),
    onMessage: (message) => {console.log(message)
      console.log(JSON.parse(message.data).Tiles)
      setSpritesData(JSON.parse(message.data).Tiles);
    }

<<<<<<< HEAD
function Game() {
  let width = window.innerWidth;
  let height = window.innerHeight;
  const WS_URL = "ws://127.0.0.1:3000/websocket";
  // const [isSignedIn, setIsSignedIn] = useState(false); // State to track if user is signed in
  // const [count, setCount] = useState(0)
  const {} = useQuery({
    queryKey: ["repoData"],
    queryFn: () =>
      fetch("ws://127.0.0.1:3000/status").then((res) => res.json()),
=======
    // Add other WebSocket event handlers as needed
>>>>>>> 04aa3d39c42ce46e81faf12924969aa755dcb562
  });

  // Handle incoming WebSocket messages
  // useEffect(() => {
  //   if (lastMessage !== null) {
  //     // Parse the JSON message and update state
  //     const data = JSON.parse(lastMessage.data);
  //     if (data.spritesData) {
  //       setSpritesData(data.spritesData);
  //     }
  //   }
  // }, [lastMessage]);

  const width = window.innerWidth;
  const height = window.innerHeight;

  return (
    <Stage
      width={width}
      height={height}
      options={{ backgroundColor: 0x323232, resolution: window.devicePixelRatio }}
    >
      <Room tiles={spritesData} />
    </Stage>
  );
};

// App component with context providers
const AppWithProviders = () => {
  const client = new QueryClient();
  return (
    <QueryClientProvider client={client}>
      <Game />
    </QueryClientProvider>
  );
};

export default AppWithProviders;

// function Game() {
//   let width = window.innerWidth;
//   let height = window.innerHeight;
//   const WS_URL = "ws://127.0.0.1:3000/websocket";
//   const [isSignedIn, setIsSignedIn] = useState(false); // State to track if user is signed in
//   // const [count, setCount] = useState(0)
//   const {} = useQuery({
//     queryKey: ["repoData"],
//     queryFn: () =>
//       fetch("ws://127.0.0.1:3000/status").then((res) => res.json()),
//   });

//   const { sendMessage } = useWebSocket(WS_URL, {
//     onOpen: () => {
//       console.log("WebSocket connection established.");
//     },
//     onError: () => {
//       console.error("WebSocket error.");
//     },
//   });

//   sendMessage("hey");

//   return (
//     <Stage width={width} height={height} options={{ backgroundColor: 0xeef1f5 }}>
//       <Container position={[0, 0]}>
//         {spritesData.map((sprite, index) => (
//           <Sprite key={index} x={sprite.x} y={sprite.y} image={sprite.id} />
//         ))}
//       </Container>
//     </Stage>
//   );
// }

// const AppWithProviders = () => {
//   const client = new QueryClient();
//   return (
//     <QueryClientProvider client={client}>
//       <Game />
//     </QueryClientProvider>
//   );
// };

// export default AppWithProviders;
