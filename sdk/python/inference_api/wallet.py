"""
Wallet management for Solana payments
"""

import json
import os
from pathlib import Path
from typing import Optional
from solana.keypair import Keypair


class WalletManager:
    """Manages Solana wallet for payments"""
    
    DEFAULT_WALLET_PATH = Path.home() / ".inference_api" / "wallet.json"
    
    def __init__(self, wallet_path: Optional[str] = None):
        """
        Initialize wallet manager
        
        Args:
            wallet_path: Path to wallet file (creates if doesn't exist)
        """
        if wallet_path:
            self.wallet_path = Path(wallet_path)
        else:
            self.wallet_path = self.DEFAULT_WALLET_PATH
    
    def get_or_create_wallet(self) -> Keypair:
        """
        Get existing wallet or create a new one
        
        Returns:
            Keypair: Solana keypair for signing transactions
        """
        if self.wallet_path.exists():
            return self.load_wallet()
        else:
            return self.create_wallet()
    
    def create_wallet(self) -> Keypair:
        """
        Create a new wallet
        
        Returns:
            Keypair: Newly created Solana keypair
        """
        # Create directory if it doesn't exist
        self.wallet_path.parent.mkdir(parents=True, exist_ok=True)
        
        # Generate new keypair
        keypair = Keypair()
        
        # Save to file
        self.save_wallet(keypair)
        
        print(f"✅ New wallet created: {keypair.pubkey()}")
        print(f"📁 Saved to: {self.wallet_path}")
        print(f"💰 Please fund this wallet with SOL to use the service")
        print(f"   Devnet faucet: https://faucet.solana.com/")
        
        return keypair
    
    def load_wallet(self) -> Keypair:
        """
        Load wallet from file
        
        Returns:
            Keypair: Loaded Solana keypair
        """
        try:
            with open(self.wallet_path, 'r') as f:
                data = json.load(f)
                # Handle both array format and object format
                if isinstance(data, list):
                    secret_key = bytes(data)
                elif isinstance(data, dict) and 'secret_key' in data:
                    secret_key = bytes(data['secret_key'])
                else:
                    raise ValueError("Invalid wallet format")
                
                keypair = Keypair.from_bytes(secret_key)
                print(f"✅ Wallet loaded: {keypair.pubkey()}")
                return keypair
        except Exception as e:
            raise Exception(f"Failed to load wallet from {self.wallet_path}: {e}")
    
    def save_wallet(self, keypair: Keypair) -> None:
        """
        Save wallet to file
        
        Args:
            keypair: Keypair to save
        """
        # Convert to list format (compatible with Solana CLI)
        secret_key = list(bytes(keypair))
        
        with open(self.wallet_path, 'w') as f:
            json.dump(secret_key, f)
        
        # Set restrictive permissions
        os.chmod(self.wallet_path, 0o600)
    
    def export_public_key(self) -> str:
        """
        Export the public key
        
        Returns:
            str: Base58-encoded public key
        """
        keypair = self.load_wallet()
        return str(keypair.pubkey())

