import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import Player from '../Game/Player'; // Import the Player component

const Lobby = () => {
  const [playerName, setPlayerName] = useState('');
  const navigate = useNavigate();

  const handlePlay = () => {
    navigate('/game', { state: { playerName } }); // Navigate to Game with playerName as state
  };

  return (
    <div>
      <h1>Lobby</h1>
      <Player />
      <input
        type="text"
        value={playerName}
        onChange={(e) => setPlayerName(e.target.value)}
        placeholder="Enter your name"
      />
      <button onClick={handlePlay}>Play</button>
    </div>
  );
};

export default Lobby;
