import React, { useState, useEffect } from 'react';
import { Entity } from "./Entities"

const Player = () => {
    const [playerPosition, setPlayerPosition] = useState({ x: 0, y: 0 });
    const speed = 5; // Speed at which the player moves
  
    const onKeyPressed = (event: KeyboardEvent) => {
      let newX = playerPosition.x;
      let newY = playerPosition.y;
  
      switch (event.key) {
        case 'w': // move up
          newY -= speed;
          break;
        case 's': // move down
          newY += speed;
          break;
        case 'a': // move left
          newX -= speed;
          break;
        case 'd': // move right
          newX += speed;
          break;
      }
  
      setPlayerPosition({ x: newX, y: newY });
    };
  
    // Add event listeners
    useEffect(() => {
      document.addEventListener('keydown', onKeyPressed);
  
      // Cleanup event listeners
      return () => {
        document.removeEventListener('keydown', onKeyPressed);
      };
    }, [playerPosition]);
  
    return (
      <Entity x={playerPosition.x} y={playerPosition.y} id={1} />
    );
  };

export default Player; 