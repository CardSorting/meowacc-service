"""
Main client for interacting with the GPU Cluster
"""

import os
import time
import json
from pathlib import Path
from typing import Optional, Dict, Any
import requests
from solana.keypair import Keypair
from solana.rpc.api import Client as SolanaClient
from PIL import Image
import io
import base64

from .exceptions import InferenceAPIError, JobTimeoutError, PaymentError
from .wallet import WalletManager


class JobResult:
    """Result of a completed inference job"""
    
    def __init__(self, job_id: str, result_data: Dict[str, Any], output_dir: Path):
        self.job_id = job_id
        self.result_data = result_data
        self.output_dir = output_dir
        self._image = None
        self._path = None
    
    @property
    def image(self) -> Image.Image:
        """Get the generated image as a PIL Image"""
        if self._image is None:
            if "image_base64" in self.result_data:
                image_data = base64.b64decode(self.result_data["image_base64"])
                self._image = Image.open(io.BytesIO(image_data))
        return self._image
    
    @property
    def path(self) -> Path:
        """Get the path where the image was saved"""
        if self._path is None:
            if self.image:
                self._path = self.output_dir / f"{self.job_id}.png"
                self.image.save(self._path)
        return self._path
    
    def save(self, path: str) -> None:
        """Save the image to a specific path"""
        if self.image:
            self.image.save(path)


class ModelAPI:
    """
    Main API client for submitting inference jobs to the decentralized GPU cluster
    
    Example:
        >>> from inference_api import ModelAPI
        >>> 
        >>> api = ModelAPI()
        >>> result = api.generate_image(
        ...     model='runwayml/stable-diffusion-v1-5',
        ...     prompt='a sunset over mountains'
        ... )
        >>> print(f"Image saved to: {result.path}")
    """
    
    def __init__(
        self,
        coordinator_url: Optional[str] = None,
        solana_rpc_url: Optional[str] = None,
        wallet_path: Optional[str] = None,
        output_dir: Optional[str] = None,
    ):
        """
        Initialize the ModelAPI client
        
        Args:
            coordinator_url: URL of the coordinator service (default: from env or localhost)
            solana_rpc_url: Solana RPC URL (default: devnet)
            wallet_path: Path to Solana wallet (default: ~/.inference_api/wallet.json)
            output_dir: Directory to save generated images (default: ./output)
        """
        self.coordinator_url = coordinator_url or os.getenv(
            "COORDINATOR_URL", "http://localhost:3000"
        )
        self.solana_rpc_url = solana_rpc_url or os.getenv(
            "SOLANA_RPC_URL", "https://api.devnet.solana.com"
        )
        
        # Initialize wallet
        self.wallet_manager = WalletManager(wallet_path)
        self.wallet = self.wallet_manager.get_or_create_wallet()
        
        # Initialize Solana client
        self.solana_client = SolanaClient(self.solana_rpc_url)
        
        # Setup output directory
        self.output_dir = Path(output_dir or "./output")
        self.output_dir.mkdir(parents=True, exist_ok=True)
    
    def generate_image(
        self,
        model: str,
        prompt: str,
        negative_prompt: Optional[str] = None,
        num_inference_steps: int = 50,
        guidance_scale: float = 7.5,
        width: int = 512,
        height: int = 512,
        queue_type: str = "standard",
        timeout: int = 300,
    ) -> JobResult:
        """
        Generate an image using AI
        
        Args:
            model: Model ID (e.g., 'runwayml/stable-diffusion-v1-5')
            prompt: Text prompt describing the image to generate
            negative_prompt: What to avoid in the image
            num_inference_steps: Number of denoising steps (more = better quality, slower)
            guidance_scale: How closely to follow the prompt (7-15 recommended)
            width: Image width in pixels
            height: Image height in pixels
            queue_type: 'priority', 'standard', or 'batch'
            timeout: Maximum time to wait for result (seconds)
        
        Returns:
            JobResult: Object containing the generated image and metadata
        
        Raises:
            JobTimeoutError: If the job doesn't complete within timeout
            PaymentError: If payment fails
            InferenceAPIError: For other errors
        """
        # Build parameters
        parameters = {
            "prompt": prompt,
            "negative_prompt": negative_prompt,
            "num_inference_steps": num_inference_steps,
            "guidance_scale": guidance_scale,
            "width": width,
            "height": height,
        }
        
        # Submit job
        job_id = self._submit_job(model, parameters, queue_type)
        
        # Wait for completion
        result = self._wait_for_completion(job_id, timeout)
        
        # Return result
        return JobResult(job_id, result, self.output_dir)
    
    def _submit_job(
        self, 
        model: str, 
        parameters: Dict[str, Any],
        queue_type: str
    ) -> str:
        """Submit a job to the coordinator"""
        
        # TODO: Create escrow transaction on Solana
        # For now, use a mock transaction signature
        escrow_tx = "mock_escrow_tx_" + str(int(time.time()))
        
        # Submit job to coordinator
        url = f"{self.coordinator_url}/api/v1/jobs"
        payload = {
            "model": model,
            "parameters": parameters,
            "queue_type": queue_type,
            "escrow_tx": escrow_tx,
        }
        
        try:
            response = requests.post(url, json=payload, timeout=30)
            response.raise_for_status()
            data = response.json()
            job_id = data["job_id"]
            
            print(f"Job submitted: {job_id}")
            print(f"Queue position: {data.get('queue_position', 'unknown')}")
            print(f"Estimated wait: {data.get('estimated_wait_time_secs', 'unknown')}s")
            
            return job_id
        except requests.RequestException as e:
            raise InferenceAPIError(f"Failed to submit job: {e}")
    
    def _wait_for_completion(self, job_id: str, timeout: int) -> Dict[str, Any]:
        """Wait for job to complete and return result"""
        
        url = f"{self.coordinator_url}/api/v1/jobs/{job_id}"
        start_time = time.time()
        last_status = None
        
        while time.time() - start_time < timeout:
            try:
                response = requests.get(url, timeout=10)
                response.raise_for_status()
                data = response.json()
                
                status = data["status"]
                
                # Print status updates
                if status != last_status:
                    print(f"Status: {status}")
                    last_status = status
                
                # Check if completed
                if status == "completed":
                    return data["result"]
                elif status in ("failed", "cancelled", "timeout"):
                    error = data.get("error", "Unknown error")
                    raise InferenceAPIError(f"Job {status}: {error}")
                
                # Wait before polling again
                time.sleep(2)
                
            except requests.RequestException as e:
                # Connection error, retry
                time.sleep(2)
                continue
        
        # Timeout reached
        raise JobTimeoutError(f"Job {job_id} did not complete within {timeout}s")
    
    def get_job_status(self, job_id: str) -> Dict[str, Any]:
        """
        Get the current status of a job
        
        Args:
            job_id: The job ID returned from generate_image
        
        Returns:
            Dict with job status information
        """
        url = f"{self.coordinator_url}/api/v1/jobs/{job_id}"
        try:
            response = requests.get(url, timeout=10)
            response.raise_for_status()
            return response.json()
        except requests.RequestException as e:
            raise InferenceAPIError(f"Failed to get job status: {e}")
    
    def cancel_job(self, job_id: str) -> bool:
        """
        Cancel a queued job (only works if not yet assigned)
        
        Args:
            job_id: The job ID to cancel
        
        Returns:
            True if cancelled successfully
        """
        url = f"{self.coordinator_url}/api/v1/jobs/{job_id}/cancel"
        try:
            response = requests.post(url, timeout=10)
            response.raise_for_status()
            return True
        except requests.RequestException as e:
            raise InferenceAPIError(f"Failed to cancel job: {e}")
    
    def list_models(self) -> list:
        """
        List available models
        
        Returns:
            List of model IDs
        """
        # TODO: Implement model listing endpoint
        return [
            "runwayml/stable-diffusion-v1-5",
            "stabilityai/stable-diffusion-xl-base-1.0",
            "CompVis/stable-diffusion-v1-4",
        ]
    
    @property
    def wallet_address(self) -> str:
        """Get the wallet public key"""
        return str(self.wallet.pubkey())
    
    def get_balance(self) -> float:
        """Get wallet SOL balance"""
        try:
            response = self.solana_client.get_balance(self.wallet.pubkey())
            lamports = response.value
            return lamports / 1e9  # Convert lamports to SOL
        except Exception as e:
            raise InferenceAPIError(f"Failed to get balance: {e}")

