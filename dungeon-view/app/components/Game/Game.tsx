// import { useState } from "react";
import useWebSocket from "react-use-websocket";
import {
  QueryClient,
  QueryClientProvider,
  useQuery,
} from "@tanstack/react-query";
import { Stage, Container, Sprite } from "@pixi/react";

// import reactLogo from "/react.svg";
// import viteLogo from "/vite.svg";

const spritesData = [
  { x: 0, y: 0, id: "/bunny.png" },
  { x: 1, y: 0, id: "/bunny.png" },
  { x: 2, y: 0, id: "/bunny.png" },
  { x: 3, y: 0, id: "/bunny.png" },
  // Add more sprites as needed
];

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
  });

  const { sendMessage } = useWebSocket(WS_URL, {
    onOpen: () => {
      console.log("WebSocket connection established.");
    },
    onError: () => {
      console.error("WebSocket error.");
    },
  });

  sendMessage("hey");

  return (
    <Stage width={width} height={height} options={{ backgroundColor: 0xeef1f5 }}>
      <Container position={[0, 0]}>
        {spritesData.map((sprite, index) => (
          <Sprite key={index} x={sprite.x} y={sprite.y} image={sprite.id} />
        ))}
      </Container>
    </Stage>
  );
}

const AppWithProviders = () => {
  const client = new QueryClient();
  return (
    <QueryClientProvider client={client}>
      <Game />
    </QueryClientProvider>
  );
};

export default AppWithProviders;
