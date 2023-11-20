// import { useState, useEffect } from "react";
// import useWebSocket from "react-use-websocket";
import {
  QueryClient,
  QueryClientProvider,
  // useQuery,
} from "@tanstack/react-query";
import { Stage } from "@pixi/react";
import Room  from "./Room"

// import reactLogo from "/react.svg";
// import viteLogo from "/vite.svg";


// const spritesData = [
//   { x: 0, y: 0, id: 0 },
//   { x: 1, y: 0, id: 1 },
//   { x: 2, y: 0, id: 1 },
//   { x: 3, y: 0, id: 1 },
// ];

const roomSize = 5; // Internal room size (5x5)
const totalSize = roomSize + 2; // Total grid size including walls


const generateRoomData = () => {
  let data = [];
  for (let y = 0; y < totalSize; y++) {
    for (let x = 0; x < totalSize; x++) {
      // Determine if it's a wall or floor tile
      const isWall = x === 0 || y === 0 || x === totalSize - 1 || y === totalSize - 1;
      data.push({ x, y, id: isWall ? 2 : 1 });
    }
  }
  return data;
};

const spritesData = generateRoomData();




// Main Game component
const Game = () => {
  // const WS_URL = "ws://backend-url/websocket"; // Replace with your WebSocket URL
  // const [spritesData, setSpritesData] = useState<TileData[]>([]);

  // // WebSocket hook
  // const { sendMessage, lastMessage } = useWebSocket(WS_URL, {
  //   onOpen: () => console.log("Connected to WebSocket"),
  //   // Add other WebSocket event handlers as needed
  // });

  // // Handle incoming WebSocket messages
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
